import {useState,type CSSProperties} from 'react';
import {Icon} from './icons';

export type ThemeMode = 'light'|'dark';
export type ThemePreset = {id:string; name:string; light:boolean; canvas:string; surface:string; accent:string};
export type Appearance = {mode:ThemeMode; light:string; dark:string};

export const defaultAppearance = (mode:ThemeMode='light'):Appearance=>({mode,light:'base-light',dark:'base-dark'});

export const builtinThemes:ThemePreset[] = [
  {id:'base-light',name:'Wayfinder Light',light:true,canvas:'#efede8',surface:'#faf9f6',accent:'#006b68'},
  {id:'base-dark',name:'Wayfinder Dark',light:false,canvas:'#181924',surface:'#1e2130',accent:'#c5baff'},
  {id:'moonlight',name:'Moonlight Silver',light:true,canvas:'#f2f3f8',surface:'#ffffff',accent:'#4637a7'},
  {id:'amethyst',name:'Royal Amethyst',light:false,canvas:'#151722',surface:'#1e2130',accent:'#c5baff'},
];

function paletteText(color:string) {
  const hex=color.slice(1);
  const channels=[0,2,4].map(offset=>{
    const value=Number.parseInt(hex.slice(offset,offset+2),16)/255;
    return value<=0.04045?value/12.92:((value+0.055)/1.055)**2.4;
  });
  return channels[0]*0.2126+channels[1]*0.7152+channels[2]*0.0722>0.179?'#000000':'#ffffff';
}

export function applyAppearance(mode:ThemeMode,preset:ThemePreset|undefined) {
  const root=document.documentElement;
  root.dataset.theme=mode;
  const names=['--palette-canvas','--palette-surface','--palette-accent','--palette-on-accent'];
  if(preset&&!preset.id.startsWith('base-')){
    root.dataset.palette=preset.id;
    const values=[preset.canvas,preset.surface,preset.accent,paletteText(preset.accent)];
    names.forEach((name,index)=>root.style.setProperty(name,values[index]));
  } else {
    delete root.dataset.palette;
    names.forEach(name=>root.style.removeProperty(name));
  }
}

function Swatches({preset}:{preset:ThemePreset}) {
  return <span className="theme-swatches" aria-hidden="true">
    {[preset.canvas,preset.surface,preset.accent].map((color,index)=><span key={index} style={{backgroundColor:color} as CSSProperties}/>)}
  </span>;
}

export function ThemeCatalog({themes,appearance,select,chooseMode}:{
  themes:ThemePreset[];
  appearance:Appearance;
  select:(preset:ThemePreset)=>void;
  chooseMode:(mode:ThemeMode)=>void;
}) {
  const [query,setQuery]=useState('');
  const shown=themes.filter(preset=>preset.name.toLocaleLowerCase().includes(query.trim().toLocaleLowerCase()));
  return <section className="settings-section">
    <h2>Appearance</h2>
    <div className="setting"><div><strong>Theme</strong><p>The toolbar recalls your last light and dark palettes.</p></div>
      <div className="row">
        {(['light','dark'] as const).map(mode=><button type="button" key={mode} className={`btn ${appearance.mode===mode?'selected':''}`}
          aria-pressed={appearance.mode===mode} onClick={()=>chooseMode(mode)}><Icon name={mode==='light'?'sun':'moon'} size="sm"/>{mode==='light'?'Light':'Dark'}</button>)}
      </div>
    </div>
    <details className="theme-catalog">
      <summary>Browse themes <span className="count">{themes.length}</span></summary>
      <label className="dialog-search"><Icon name="search" size="sm"/><span className="sr-only">Search themes</span>
        <input type="search" placeholder="Search themes" value={query} onChange={event=>setQuery(event.target.value)}/></label>
      {(['light','dark'] as const).map(mode=>{
        const items=shown.filter(preset=>preset.light===(mode==='light'));
        return items.length>0&&<section className="theme-group" key={mode} aria-label={mode==='light'?'Light palettes':'Dark palettes'}>
          <h3>{mode==='light'?'Light themes':'Dark themes'}</h3>
          <div className="theme-grid">{items.map(preset=><button key={preset.id} type="button" className="theme-option"
            aria-pressed={appearance[mode]===preset.id} onClick={()=>select(preset)}>
            <Swatches preset={preset}/><span>{preset.name}</span>
            {appearance[mode]===preset.id&&<Icon name="check" size="sm"/>}
          </button>)}</div>
        </section>;
      })}
      {!shown.length&&<p className="card-empty">No themes match that search.</p>}
    </details>
  </section>;
}
