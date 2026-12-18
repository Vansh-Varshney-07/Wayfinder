import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {runInNewContext} from 'node:vm';
const js=readFileSync(new URL('./src/browser_action.js',import.meta.url),'utf8');
function execute(action,{type='text',quantity=1,changed=false,covered=false,reject=false,detach=false}={}){
  let clicks=0,events=[],found='',notice='';
  class Input{set value(text){this.saved=text} get value(){return this.saved}}
  const el=Object.assign(new Input(),{
    type,placeholder:'Example',name:'test',labels:[],tagName:'INPUT',
    getClientRects:()=>[{}],closest:()=>null,getAttribute:()=>null,
    contains:()=>!covered,scrollIntoView(){},getBoundingClientRect:()=>({}),
    isConnected:true,focus(){if(detach)this.isConnected=false},click(){clicks++},
    dispatchEvent(ev){events.push(ev.type);if(reject)this.saved=''}
  });
  const document={querySelectorAll:()=>Array(quantity).fill(el),elementFromPoint:()=>el,
    body:{append(note){notice=note.textContent}},createElement:()=>({style:{}})};
  const window={find:text=>{found=text;return true}};window.top=window;
  runInNewContext('(()=>{'+js+'})()',{window,document,location:{href:changed?'other':'test'},url:'test',action,
    target:'Example',value:'sample',HTMLInputElement:Input,Event,getComputedStyle:()=>({visibility:'visible'}),setTimeout(){},requestAnimationFrame:fn=>fn()});
  return {clicks,events,value:el.saved,found,notice};
}
test('browser checks the field after focus and after page handlers',()=>{
  assert.match(execute('fill').notice,/Field filled/);
  assert.match(execute('fill',{reject:true}).notice,/rejected/);
  assert.deepEqual(execute('fill',{detach:true}).events,[]);
});
test('browser chooses only visible unambiguous targets on the reviewed page',()=>{
  assert.equal(execute('click').clicks,1);
  for(const options of [{quantity:0},{quantity:2},{changed:true},{covered:true}])assert.equal(execute('click',options).clicks,0);
  assert.equal(execute('find').found,'Example');
});
test('browser fills plain text and refuses password fields',()=>{
  assert.equal(execute('fill').value,'sample');
  assert.deepEqual(execute('fill').events,['input','change']);
  assert.equal(execute('fill',{type:'password'}).value,undefined);
});
