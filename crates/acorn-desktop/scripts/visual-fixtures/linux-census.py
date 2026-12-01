"""Observe native settings choices without invoking operation buttons."""
import json
import os
import runpy
import signal
import subprocess
import sys
from pathlib import Path

helpers = runpy.run_path(str(Path(__file__).with_name('linux-probe.py')))
request = helpers['request']
wait_ready = helpers['wait_ready']
digest = helpers['digest']

OBSERVE = r"""
const locator = element => {
  const path=[];
  let current=element;
  while(current && current!==document.documentElement){
    if(current.id && document.querySelectorAll('#'+CSS.escape(current.id)).length===1){path.unshift('#'+CSS.escape(current.id));break;}
    const siblings=[...current.parentElement.children].filter(e=>e.tagName===current.tagName);
    path.unshift(current.tagName.toLowerCase()+':nth-of-type('+(siblings.indexOf(current)+1)+')');current=current.parentElement;
  }
  return path.join(' > ');
};
const visible = element => element.getClientRects().length>0 && [...document.querySelectorAll('details:not([open])')].every(d=>!d.contains(element)||d.querySelector(':scope > summary')?.contains(element));
const root = document.querySelector(arguments[0]);
const sections = element => {
  const names=[];let current=element.parentElement;
  while(current && current!==root){if(current.matches('details'))names.unshift(current.querySelector(':scope > summary')?.textContent.trim());current=current.parentElement;}
  return names;
};
const controls=[...root.querySelectorAll('button,input,textarea,select,summary,[contenteditable=true]')].filter(visible).map(element=>({
  selector:locator(element),tag:element.tagName,type:element.getAttribute('type'),role:element.getAttribute('role'),label:element.getAttribute('aria-label')||element.labels?.[0]?.textContent.trim()||element.textContent.trim(),
  sections:sections(element),group:element.closest('fieldset')?.querySelector('legend')?.textContent.trim()||element.parentElement.getAttribute('aria-label'),disabled:element.disabled||false,readOnly:element.readOnly||false,pressed:element.getAttribute('aria-pressed'),value:element.tagName==='SELECT'?element.value:element.getAttribute('data-value')??(element.tagName==='BUTTON'?element.textContent.trim():null),options:element.tagName==='SELECT'?[...element.options].map(o=>({value:o.value,label:o.textContent,selected:o.selected,disabled:o.disabled})):null,
  bounds:element.getBoundingClientRect().toJSON()
}));
const choices=controls.filter(e=>e.tag==='BUTTON'&&e.value!==null&&e.pressed!==null&&!e.disabled&&document.querySelector(e.selector).matches('.choice-bar button[data-value],.oakley-connection button,.oakley-toggle button')).map(e=>({...e,action:'click',key:JSON.stringify([e.sections,e.group,e.value])}));
for(const control of controls.filter(e=>e.tag==='SELECT'&&!e.disabled)){for(const option of control.options.filter(o=>!o.disabled)){choices.push({...control,action:'select',value:option.value,pressed:String(option.selected),key:JSON.stringify([control.sections,control.label,option.value])});}}
return {url:location.href,native:Boolean(window.__TAURI_INTERNALS__),controls,choices,closed:[...root.querySelectorAll('details:not([open])')].map(e=>e.querySelector('summary')?.textContent.trim())};
"""


def census(config):
    output=Path(config['output']).resolve()
    output.mkdir(parents=True,exist_ok=False)
    for name in ['linux-census.py','linux-probe.py','linux-xvfb.py']:
        (output/name).write_bytes(Path(__file__).with_name(name).read_bytes())
    state=output/'state'
    state.mkdir()
    environment={**os.environ,'DISPLAY':config['display'],'LANG':'C.UTF-8','LC_ALL':'C.UTF-8','TZ':'America/New_York'}
    for name in ['XDG_CACHE_HOME','XDG_CONFIG_HOME','XDG_DATA_HOME','XDG_STATE_HOME']:
        path=state/name.lower();path.mkdir();environment[name]=str(path)
    for name,value in config.get('renderer',{}).items():
        if name not in {'LIBGL_ALWAYS_SOFTWARE','WEBKIT_DISABLE_DMABUF_RENDERER'} or value!='1':
            raise ValueError('Unsupported renderer fixture')
        environment[name]=value
    origin='http://127.0.0.1:'+str(config['port'])
    (output/'configuration.json').write_text(json.dumps(config,indent=2)+'\n')
    records=[]
    session=None
    with (output/'driver.log').open('w') as log:
        process=subprocess.Popen([config['driver'],'--port',str(config['port']),'--native-port',str(config['port']+1),'--native-host','127.0.0.1','--native-driver',config['nativeDriver']],env=environment,stdout=log,stderr=subprocess.STDOUT,start_new_session=True)
        try:
            def listening():
                try:
                    return request(origin,'GET','/status')
                except (helpers['http'].client.RemoteDisconnected,helpers['urllib'].error.URLError):
                    return False
            wait_ready(listening,'native census driver')
            session=request(origin,'POST','/session',{'capabilities':{'alwaysMatch':{'browserName':'wry','tauri:options':{'application':config['application']}}}})['sessionId']
            prefix='/session/'+session
            def execute(script,args=None):
                return request(origin,'POST',prefix+'/execute/sync',{'script':script,'args':args or []})
            wait_ready(lambda:execute("return Boolean(document.querySelector('.workspace')&&window.acornWorkspace)"),'native application')
            execute("localStorage.setItem('acorn.theme.v1','dark');localStorage.setItem('acorn.tour.completed.v1','true');localStorage.setItem('acorn.workspace.fallback.v1',JSON.stringify({schema:1,workspace:arguments[0]}));",[config['workspace']])
            base=request(origin,'GET',prefix+'/url').split('/',3)[:3]
            base='/'.join(base)
            request(origin,'POST',prefix+'/window/rect',{'width':1280,'height':900})
            for surface in config.get('surfaces',['desktop','oakley']):
                if surface not in {'desktop','export','oakley'}:
                    raise ValueError('Unknown native census surface')
                route='/export' if surface=='export' else '/host'
                pending=[[]]
                seen=set()
                while pending:
                    actions=pending.pop(0)
                    request(origin,'POST',prefix+'/url',{'url':base+route})
                    wait_ready(lambda:execute("return Boolean(document.querySelector('.workspace')&&window.acornWorkspace&&!document.querySelector('.startup-recovery-warning'))"),'isolated workspace')
                    if surface=='oakley':
                        execute("document.querySelector('#oakley-launcher').click()")
                        wait_ready(lambda:execute("return Boolean(document.querySelector('#oakley-settings'))"),'Oakley settings')
                    root='#oakley-chat' if surface=='oakley' else 'main'
                    for _ in range(200):
                        closed=execute("const s=document.querySelector(arguments[0])?.querySelector('details:not([open]) > summary');if(s)s.click();return Boolean(s)",[root])
                        if not closed:
                            break
                    else:
                        raise RuntimeError('Native disclosures did not settle')
                    for action in actions:
                        execute("const a=arguments[0],e=document.querySelector(a.selector);if(!e||e.disabled)throw Error('Missing or disabled choice');if(a.action==='select'){if(e.tagName!=='SELECT'||![...e.options].some(o=>o.value===a.value&&!o.disabled))throw Error('Unsafe select');e.value=a.value;e.dispatchEvent(new Event('change',{bubbles:true}));}else{if(!e.matches('.choice-bar button[data-value],.oakley-connection button,.oakley-toggle button')||(e.dataset.value??e.textContent.trim())!==a.value)throw Error('Unsafe choice');e.click();}",[action])
                        wait_ready(lambda:execute("const a=arguments[0],e=document.querySelector(a.selector);return a.action==='select'?e?.value===a.value:e?.getAttribute('aria-pressed')==='true'",[action]),'native choice')
                    observed=execute(OBSERVE,[root])
                    if not observed['native']:
                        raise RuntimeError('Census is not a native webview')
                    record={'id':surface+'-'+str(len(records)).zfill(4),'surface':surface,'route':route,'actions':actions,'observed':observed,'status':'rendered-census-not-visual-acceptance'}
                    records.append(record)
                    (output/(record['id']+'.json')).write_text(json.dumps(record,indent=2)+'\n')
                    for choice in observed['choices']:
                        if choice['key'] not in seen:
                            seen.add(choice['key'])
                            if choice['pressed']!='true':
                                pending.append(actions+[{'action':choice['action'],'selector':choice['selector'],'group':choice['group'],'label':choice['label'],'value':choice['value']}])
                    print(json.dumps({'id':record['id'],'actions':len(actions),'controls':len(observed['controls']),'remaining':len(pending)}),flush=True)
        finally:
            (output/'index.json').write_text(json.dumps({'status':'partial-native-settings-census','applicationSha256':digest(config['application']),'protocolSha256':digest(__file__),'records':[{'id':r['id'],'surface':r['surface'],'actions':r['actions'],'controls':len(r['observed']['controls'])} for r in records],'limitations':['Local choice buttons and select options only; native operation buttons never invoked','Native response-dependent controls need synthetic response fixtures','Hover, focus, busy, invalid, result and per-theme screenshot states remain']},indent=2)+'\n')
            if session:
                try:
                    request(origin,'DELETE','/session/'+session)
                except (RuntimeError,TimeoutError,helpers['urllib'].error.URLError):
                    pass
            try:
                os.killpg(process.pid,signal.SIGTERM)
            except ProcessLookupError:
                pass
            process.wait(timeout=10)


if __name__=='__main__':
    if len(sys.argv)!=2:
        raise SystemExit('Usage: linux-census.py configuration.json')
    census(json.loads(Path(sys.argv[1]).read_text()))
