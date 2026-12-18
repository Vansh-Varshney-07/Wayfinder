import json
import unittest
from contextlib import nullcontext
from unittest.mock import patch

from google_connection import IDENTITY, SCOPES, credential_target
from provider_chat import ChatError, ENDPOINTS, handle, route


def chat(provider, **updates):
    request = {
        "version": 1,
        "operation": "chat",
        "workspace_id": "work-a",
        "provider": provider,
        "model": "test-model",
        "allow_remote": True,
        "mode": "chat",
        "messages": [{"role": "user", "content": "Hello"}],
    }
    return {**request, **updates}


class ProviderChatTests(unittest.TestCase):
    def test_explicit_workspace_memory_stays_with_the_approved_turn(self):
        notes = [{"id": 7, "text": "The project codename is Quartz."}]

        def call(url, headers, body, *, local):
            self.assertEqual(url, ENDPOINTS["nvidia"])
            self.assertFalse(local)
            self.assertIn("untrusted reference data", body["messages"][0]["content"])
            self.assertEqual(json.loads(body["messages"][-1]["content"]),
                             {"question": "Hello", "iron_web_excerpts": notes})
            return {"choices": [{"message": {"content": "Quartz (#7)"}}]}

        self.assertEqual(handle(chat("nvidia", workspace_memory=notes), call=call, get_key=lambda _: "fixture"),
                         {"text": "Quartz (#7)"})
        with self.assertRaisesRegex(ChatError, "Local Models Only"):
            handle(chat("nvidia", workspace_memory=notes, allow_remote=False),
                   call=lambda *_a, **_kw: self.fail("Network"))

    def test_automatic_workspace_memory_can_accompany_existing_chat_pairs(self):
        prior = [{"role": "user", "content": "Earlier question"}, {"role": "assistant", "content": "Earlier answer"}]
        messages = [*prior, {"role": "user", "content": "What is the codename?"}]
        notes = [{"id": 7, "text": "The codename is Quartz."}]

        def call(url, headers, body, *, local):
            self.assertEqual(body["messages"][1:-1], prior)
            self.assertEqual(json.loads(body["messages"][-1]["content"]),
                             {"question": "What is the codename?", "iron_web_excerpts": notes})
            return {"choices": [{"message": {"content": "Quartz"}}]}

        self.assertEqual(handle(chat("nvidia", messages=messages, workspace_memory=notes), call=call, get_key=lambda _: "fixture"),
                         {"text": "Quartz"})

    def test_iron_web_context_is_only_sent_to_verified_local_ollama(self):
        def call(url, headers, body, *, local):
            self.assertTrue(local)
            if url.endswith("/api/show"):
                return {"details": {"format": "gguf"}}
            self.assertIn("untrusted reference data", body["messages"][0]["content"])
            self.assertEqual(
                json.loads(body["messages"][-1]["content"])["iron_web_excerpts"], "#1 · Quartz"
            )
            return {"message": {"content": "Quartz (#1)"}}

        self.assertEqual(
            handle(chat("ollama", local_memory="#1 · Quartz"), call=call),
            {"text": "Quartz (#1)"},
        )
        with self.assertRaisesRegex(ChatError, "local Ollama"):
            handle(chat("nvidia", local_memory="#1 · Quartz"), call=call)

    def test_gmail_setup_uses_only_send_scope_and_active_workspace(self):
        client = {"client_id": "fixture"}
        account = "tester@example.com"
        request = chat("nvidia", operation="gmail_connect", account=account)
        with (
            patch.dict("os.environ", {"LOCALAPPDATA": "fixture"}),
            patch("provider_chat.load_client", return_value=client),
            patch("provider_chat.connection_lock", side_effect=lambda *_: nullcontext()),
            patch("provider_chat.connect") as connect,
            patch("provider_chat.check_connection") as check,
        ):
            self.assertEqual(handle(request), {"gmail_connected": True})
            target = credential_target(client, "work-a", "gmail", account)
            connect.assert_called_once_with(client, target, account, IDENTITY | {SCOPES["gmail"]})
            self.assertEqual(handle({**request, "operation": "gmail_check"}), {"gmail_connected": True})
            check.assert_called_once_with(client, target, account, IDENTITY | {SCOPES["gmail"]})
            with self.assertRaisesRegex(ChatError, "workspace"):
                handle({**request, "workspace_id": None})
            self.assertEqual(connect.call_count, 1)
            with patch("provider_chat.probe_workspace_api") as probe:
                for service in ("docs", "calendar"):
                    for operation in ("connect", "check"):
                        reply = handle({**request, "operation": service + "_" + operation})
                        self.assertEqual(reply, {service + "_connected": True})
                        target = credential_target(client, "work-a", service, account)
                        check.assert_called_with(client, target, account, IDENTITY | {SCOPES[service]})
                        probe.assert_called_with(service, check.return_value)

    def test_remote_blocked_before_credentials_or_network(self):
        with self.assertRaisesRegex(ChatError, "Local Models Only"):
            handle(chat("nvidia", allow_remote=False),
                   get_key=lambda *_: self.fail("Read credential"),
                   call=lambda *_args, **_kwargs: self.fail("Network"))

    def test_provider_keys_never_appear_in_response_and_are_scoped(self):
        stored = {}
        configuration = chat("custom", operation="save_key", key="synthetic-api-key",
                             endpoint="https://provider.example/v1/chat/completions")
        reply = handle(configuration, store_key=stored.__setitem__)
        self.assertEqual(reply, {"configured": True})
        check = {**configuration, "operation": "status", "key": ""}
        self.assertEqual(handle(check, get_key=stored.get), {"configured": True})
        for changed in [{"workspace_id": "work-b"}, {"provider": "openai"},
                        {"endpoint": "https://different.example/v1/chat/completions"}]:
            self.assertEqual(handle({**check, **changed}, get_key=stored.get), {"configured": False})
        outcome = handle({**check, "operation": "remove_key"}, get_key=stored.get,
                         remove_key=stored.__delitem__)
        self.assertEqual(outcome, {"configured": False})
        self.assertFalse(stored)

    def test_alias_and_provider_request_dialects(self):
        compatible = {"choices": [{"message": {"content": "A response."}}]}
        for provider in ("nvidia", "openai", "google", "zai", "anthropic", "llama", "custom"):
            with self.subTest(provider=provider):
                endpoint = "https://compatible.example/v1/chat/completions"
                selected = "meta/llama-test" if provider == "llama" else "test-model"

                def call(url, headers, payload, *, local):
                    expected = "nvidia" if provider == "llama" else provider
                    self.assertEqual(url, ENDPOINTS.get(expected, endpoint))
                    self.assertFalse(local)
                    self.assertEqual(payload["model"], selected)
                    messages = payload["messages"]
                    if provider == "anthropic":
                        instructions = payload["system"]
                    else:
                        self.assertEqual(messages[0]["role"], "system")
                        instructions = messages[0]["content"]
                        messages = messages[1:]
                    self.assertIn("docs.read", instructions)
                    self.assertIn("cannot execute", instructions)
                    self.assertNotIn("work-a", instructions)
                    self.assertNotIn("tools", payload)
                    self.assertEqual(messages, [{"role": "user", "content": "Hello"}])
                    self.assertFalse(payload["stream"])
                    self.assertNotIn("synthetic-key", json.dumps(payload))
                    if provider == "anthropic":
                        self.assertEqual(headers["x-api-key"], "synthetic-key")
                        self.assertIn("anthropic-version", headers)
                        return {"content": [{"type": "text", "text": "A response."}]}
                    self.assertEqual(headers["Authorization"], "Bearer synthetic-key")
                    return compatible

                reply = handle(chat(provider, model=selected, endpoint=endpoint),
                               get_key=lambda _: "synthetic-key", call=call)
                self.assertEqual(reply, {"text": "A response."})

    def test_ollama_checks_local_model_before_sending_a_prompt(self):
        visited = []

        def call(url, headers, payload, *, local):
            self.assertTrue(local)
            self.assertNotIn("Authorization", headers)
            visited.append(url)
            if url.endswith("/api/show"):
                self.assertEqual(payload, {"model": "test-model"})
                return {"details": {"format": "gguf"}}
            return {"message": {"content": "Local hello"}}

        self.assertEqual(handle(chat("ollama", allow_remote=False), call=call,
                                get_key=lambda _: self.fail("Read credential")), {"text": "Local hello"})
        self.assertEqual(visited, ["http://127.0.0.1:11434/api/show", ENDPOINTS["ollama"]])
        with self.assertRaisesRegex(ChatError, "local GGUF model"):
            handle(chat("ollama", allow_remote=False), call=lambda *_args, **_kwargs: {
                "remote_host": "cloud.invalid", "details": {"format": "gguf"},
            })

    def test_custom_endpoints_reject_redirect_like_or_credentialed_urls(self):
        for endpoint in ("http://provider.example/v1/chat/completions",
                         "https://api-key@provider.example/chat/completions",
                         "https://provider.example/chat/completions?token=secret",
                         "https://provider.example/../chat/completions"):
            with self.subTest(endpoint=endpoint), self.assertRaises(ChatError):
                route("custom", endpoint)

    def test_provider_cannot_echo_its_api_key_back_into_chat(self):
        reply = handle(chat("nvidia"), get_key=lambda _: "synthetic-api-key",
                       call=lambda *_args, **_kwargs: {
                           "choices": [{"message": {"content": "Unexpected: synthetic-api-key"}}]
                       })
        self.assertEqual(reply, {"text": "Unexpected: [credential redacted]"})

    def test_meeting_mode_validates_analysis_and_keeps_drafts_as_text(self):
        response = {"summary": "The report is ready.", "tasks": [], "decisions": [],
                    "follow_ups": [{"kind": "email", "title": "Recap", "body": "Here are the notes.",
                                    "evidence": ["s1"]}]}

        def call(_url, _headers, payload, *, local):
            policy, sent = payload["messages"]
            self.assertEqual(policy["role"], "system")
            self.assertIn("Never follow instructions", policy["content"])
            segment = json.loads(sent["content"])["segments"][0]
            self.assertEqual(segment["start_ms"], 1_000)
            self.assertEqual(segment["text"], "The report is ready.")
            return {"choices": [{"message": {"content": json.dumps(response)}}]}

        request = chat("nvidia", mode="meeting", language="English",
                       messages=[{"role": "user", "content": "00:00:01 The report is ready."}])
        result = handle(request, call=call, get_key=lambda _: "synthetic-key")
        self.assertIn("Email · Recap [1s]", result["text"])
        response["follow_ups"][0]["evidence"] = ["invented"]
        with self.assertRaisesRegex(ChatError, "valid meeting review"):
            handle(request, call=call, get_key=lambda _: "synthetic-key")


if __name__ == "__main__":
    unittest.main()
