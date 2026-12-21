const pages=['prompt','building','mcp'];
export function workspaceNavigation({nav,workspace,onChange=()=>{}}){
 let current='prompt',start=null;
 const tabs=[...nav.querySelectorAll('[data-page]')];
 const panel=key=>workspace.querySelector(`#page-${key}`);
 function show(key,{focus=false,scroll=true}={}){
  if(!pages.includes(key)||key===current&&!focus)return;
  const previous=current;current=key;
  for(const tab of tabs){const selected=tab.dataset.page===key;tab.setAttribute('aria-selected',String(selected));tab.tabIndex=selected?0:-1;panel(tab.dataset.page).hidden=!selected;}
  if(focus)tabs.find(t=>t.dataset.page===key).focus({preventScroll:true});
  if(scroll&&previous!==key)window.scrollTo({top:0,behavior:'instant'});
  onChange(key);
 }
 nav.addEventListener('click',e=>{const button=e.target.closest('[data-page]');if(button)show(button.dataset.page);});
 nav.addEventListener('keydown',e=>{let index=pages.indexOf(current);if(e.key==='ArrowLeft')index=(index+2)%3;else if(e.key==='ArrowRight')index=(index+1)%3;else if(e.key==='Home')index=0;else if(e.key==='End')index=2;else return;e.preventDefault();show(pages[index],{focus:true});});
 // The canvas and floor strip keep native pan; don't intercept form interactions.
 const exclusions='input,textarea,button,select,a,summary,.tower-stage,.tower-floor-controls,pre,[contenteditable]';
 workspace.addEventListener('touchstart',e=>{start=e.touches.length===1&&!e.target.closest(exclusions)?{x:e.touches[0].clientX,y:e.touches[0].clientY}:null;},{passive:true});
 workspace.addEventListener('touchend',e=>{if(!start)return;const {clientX,clientY}=e.changedTouches[0],dx=clientX-start.x,dy=clientY-start.y;start=null;if(Math.abs(dx)<58||Math.abs(dx)<2*Math.abs(dy))return;show(pages[pages.indexOf(current)+(dx<0?1:-1)]);},{passive:true});
 workspace.addEventListener('touchcancel',()=>{start=null;},{passive:true});
 return {show,current:()=>current};
}

export function taskMilestone({events=[],working=false,status='',research={}}){
 const records=events.filter(e=>typeof e?.kind==='string');
 const has=(...kinds)=>records.some(e=>kinds.includes(e.kind));
 if(status==='completed'||has('completed'))return {value:100,label:'Completed',detail:'The harness recorded completion. Review the result and its acceptance evidence.'};
 if(['failed','cancelled','blocked','incomplete','storage_error','interrupted'].includes(status))return {value:null,label:status.replaceAll('_',' '),detail:'This run did not finish successfully. Review the outcome before retrying.'};
 if(working){
  if(has('completion_review','coordination_independent_review'))return {value:85,label:'Review',detail:'Independent reviewer and any registered checks verify the result.'};
  if(has('plan_accepted','tool_started','agent_completed','coordination_candidate_submitted','working'))return {value:55,label:'Execution',detail:'Agents are working on the plan and collecting results.'};
  if(has('route_accepted','planning','round_started'))return {value:25,label:'Planning',detail:'The harness is assigning models and preparing the work.'};
  return {value:10,label:'Starting',detail:'Starting a run on the connected harness.'};
 }
 if(research.enabled)return {value:null,label:'Idle research',detail:research.phase?'Mac research status: '+String(research.phase).slice(0,120):'Waiting for the next bounded local research cycle.'};
 return {value:null,label:'No active task',detail:'Progress appears when a real task starts. Research is not running in this preview.'};
}

export const milestones=[
 ['2023-03-14','GPT‑4 announced','https://openai.com/index/gpt-4-research/'],
 ['2024-11-25','Model Context Protocol announced','https://www.anthropic.com/news/model-context-protocol'],
 ['2025-05-16','Codex research preview announced','https://openai.com/index/introducing-codex/'],
 ['2026-03-05','GPT‑5.4 released in ChatGPT, the API and Codex','https://openai.com/index/introducing-gpt-5-4/'],
];
export function safeAnswer(text){
 // No stream of model internals; remove local model reasoning delimited by known tags, including unfinished blocks.
 return typeof text==='string'?text.replace(/<(?:think|thinking|analysis|reasoning)\b[^>]*>[\s\S]*?(?:<\/(?:think|thinking|analysis|reasoning)\s*>|$)/gi,'').trim():'';
}
