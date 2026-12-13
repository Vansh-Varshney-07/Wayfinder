import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {runInNewContext} from 'node:vm';
const js=readFileSync(new URL('./src/browser_action.js',import.meta.url),'utf8');
function execute(action,{type='text',quantity=1,changed=false,covered=false}={}){
  let clicks=0,events=[],found='';
  class Input{set value(text){this.saved=text}}
  const el=Object.assign(new Input(),{
    type,placeholder:'Example',name:'test',labels:[],tagName:'INPUT',
    getClientRects:()=>[{}],closest:()=>null,getAttribute:()=>null,
    contains:()=>!covered,scrollIntoView(){},getBoundingClientRect:()=>({}),
    focus(){},click(){clicks++},dispatchEvent(ev){events.push(ev.type)}
  });
  const document={querySelectorAll:()=>Array(quantity).fill(el),elementFromPoint:()=>el,
    body:{append(){}},createElement:()=>({style:{}})};
  const window={find:text=>{found=text;return true}};window.top=window;
  runInNewContext('(()=>{'+js+'})()',{window,document,location:{href:changed?'other':'test'},url:'test',action,
    target:'Example',value:'sample',HTMLInputElement:Input,Event,getComputedStyle:()=>({visibility:'visible'}),setTimeout(){}});
  return {clicks,events,value:el.saved,found};
}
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
