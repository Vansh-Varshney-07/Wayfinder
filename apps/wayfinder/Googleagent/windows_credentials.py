"""Windows Credential Manager storage for the developer OAuth connector."""

import ctypes
from ctypes import wintypes


GENERIC = 1
LOCAL_MACHINE = 2  # Persists for the current Windows user on this device.


class Credential(ctypes.Structure):
    _fields_ = [
        ("flags", wintypes.DWORD),
        ("type", wintypes.DWORD),
        ("target", wintypes.LPWSTR),
        ("comment", wintypes.LPWSTR),
        ("last_written", wintypes.FILETIME),
        ("blob_size", wintypes.DWORD),
        ("blob", ctypes.POINTER(ctypes.c_ubyte)),
        ("persist", wintypes.DWORD),
        ("attribute_count", wintypes.DWORD),
        ("attributes", ctypes.c_void_p),
        ("target_alias", wintypes.LPWSTR),
        ("user_name", wintypes.LPWSTR),
    ]


def credential_api():
    api = ctypes.WinDLL("Advapi32.dll", use_last_error=True)
    api.CredWriteW.argtypes = [ctypes.POINTER(Credential), wintypes.DWORD]
    api.CredReadW.argtypes = [
        wintypes.LPCWSTR, wintypes.DWORD, wintypes.DWORD,
        ctypes.POINTER(ctypes.POINTER(Credential)),
    ]
    api.CredDeleteW.argtypes = [wintypes.LPCWSTR, wintypes.DWORD, wintypes.DWORD]
    api.CredFree.argtypes = [ctypes.c_void_p]
    api.CredFree.restype = None
    return api


def write_secret(target, value):
    raw = value.encode("utf-8")
    if len(raw) > 2_560:
        raise ValueError("The token exceeds the Windows generic credential limit.")
    buffer = (ctypes.c_ubyte * len(raw)).from_buffer_copy(raw)
    entry = Credential(type=GENERIC, target=target, blob_size=len(raw), blob=buffer,
                       persist=LOCAL_MACHINE, user_name="Wayfinder Googleagent")
    if not credential_api().CredWriteW(ctypes.byref(entry), 0):
        raise ctypes.WinError(ctypes.get_last_error())


def read_secret(target):
    api = credential_api()
    pointer = ctypes.POINTER(Credential)()
    if not api.CredReadW(target, GENERIC, 0, ctypes.byref(pointer)):
        raise ctypes.WinError(ctypes.get_last_error())
    try:
        entry = pointer.contents
        return ctypes.string_at(entry.blob, entry.blob_size).decode("utf-8")
    finally:
        api.CredFree(pointer)


def delete_secret(target):
    if not credential_api().CredDeleteW(target, GENERIC, 0):
        raise ctypes.WinError(ctypes.get_last_error())
