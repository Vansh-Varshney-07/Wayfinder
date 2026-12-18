if (window.top !== window || location.href !== url) return;
if (action === 'back') return history.back();
if (action === 'reload') return location.reload();
const notify = text => {
  const note = document.createElement('div');
  note.textContent = 'Wayfinder · ' + text;
  note.style.cssText = 'position:fixed;top:16px;right:16px;max-width:360px;background:#172634;color:white;padding:16px;border-radius:10px;font:15px system-ui;z-index:2147483647';
  document.body.append(note);
  setTimeout(() => note.remove(), 5500);
};
if (action === 'find') {
  if (!window.find(target,false,false,true)) notify('Text not found.');
  return;
}
const normalize = s => (s||'').trim().replace(/\s+/g,' ').toLowerCase();
const selector = action==='fill' ? 'input,textarea' : 'a,button,[role=button],input[type=submit]';
const matches = Array.from(document.querySelectorAll(selector)).filter(el=>{
  if (!el.getClientRects().length || el.disabled || el.closest('[hidden],[inert],[aria-disabled="true"],:disabled') || getComputedStyle(el).visibility!=='visible') return false;
  return [el.getAttribute('aria-label'),el.placeholder,el.innerText,el.type==='submit'?el.value:null,...Array.from(el.labels||[],x=>x.innerText)].some(s=>normalize(s)===normalize(target));
});
if (matches.length!==1) return notify('Expected exactly one visible match. Found '+matches.length+'.');
const el=matches[0];
el.scrollIntoView({block:'center'});
const r=el.getBoundingClientRect();
if (!el.contains(document.elementFromPoint(r.left+r.width/2,r.top+r.height/2))) return notify('Target is covered. Use the page directly.');
if(action==='click') return el.click();
if(el.readOnly || !['text','search','email','url','textarea'].includes(el.type) ||
   /password|one-time-code|cc-|card|security code|passcode|otp/i.test([el.autocomplete,el.name,el.id,target].join(' '))) return notify('Fill this field manually.');
el.focus();
if (!el.isConnected || location.href !== url || el.readOnly || el.disabled) return notify('Field changed. Check the page before continuing.');
const proto=el.tagName==='TEXTAREA'?HTMLTextAreaElement.prototype:HTMLInputElement.prototype;
Object.getOwnPropertyDescriptor(proto,'value').set.call(el,value);
el.dispatchEvent(new Event('input',{bubbles:true}));
el.dispatchEvent(new Event('change',{bubbles:true}));
requestAnimationFrame(()=>{
  if (location.href !== url) return;
  notify(el.isConnected && el.value===value
    ? 'Field filled. Check before submitting.'
    : 'The page changed or rejected the value. Review the field manually.');
});
