// Actual building DOM with explicitly simulated company/session records.
// This exercises history isolation, not model inference or task execution.
import assert from 'node:assert/strict';
import {mkdir,writeFile} from 'node:fs/promises';
import {chromium} from '@playwright/test';

const [origin,output]=process.argv.slice(2),target=new URL(origin);
assert.equal(target.protocol,'http:');assert.equal(target.hostname,'127.0.0.1');
assert.equal(target.username,'');assert.equal(target.password,'');
await mkdir(output,{recursive:true,mode:0o700});
const browser=await chromium.launch({channel:'chrome',headless:true});
try {
 const page=await browser.newPage(),errors=[],blocked=[];
 const first='session-ui-first',second='session-ui-second';
 let delayCompany=null,release,seen;
 const stage=company=>{
  delayCompany=company;
  const pending=new Promise(resolve=>{release=resolve;});
  const started=new Promise(resolve=>{seen=resolve;});
  return {pending,started};
 };
 let delayed;
 page.on('pageerror',e=>errors.push(e.message));
 await page.route('**/*',async route=>{
  const request=route.request(),url=new URL(request.url());
  if(url.origin!==origin){blocked.push('external');return route.abort();}
  const body=request.method()==='POST'?request.postDataJSON():null;
  if(url.pathname==='/api/config'){
   const config=await(await route.fetch()).json();config.ceo_direct_answers=true;
   return route.fulfill({json:config});
  }
  if(body?.op==='status')return route.fulfill({json:{name:'SIMULATED company',tiers:[],events:[],jobs:[],training:[],milestones:[],meetings:[]}});
  const match=url.pathname.match(/^\/api\/companies\/(session-ui-first|session-ui-second)\/planning(?:\/(.*))?$/);
  if(request.method()==='GET'&&match){
   const company=match[1],id=company+'-saved';
   if(!match[2]){
    if(delayCompany===company){delayCompany=null;seen();await delayed.pending;}
    return route.fulfill({json:{sessions:[{id,status:'answered'}]}});
   }
   assert.equal(match[2],id);
   return route.fulfill({json:{id,revision:1,status:'answered',answer_origin:'local_ceo_generated',verification_state:'generated_unverified',messages:[{role:'ceo',message:'SIMULATED '+company+' answer'}],policy_installed:false,tools_executed:false}});
  }
  if(request.method()==='POST'&&body?.op!=='usage'){blocked.push(url.pathname);return route.abort();}
  return route.continue();
 });
 await page.goto(origin+'/');await page.locator('.connection-settings > summary').click();
 await page.locator('#base').fill(origin);
 await page.locator('#company-id').evaluate((input,value)=>{input.value=value;},first);
 await page.locator('#connect').click();
 await page.getByText('Saved conversations, team review & tools',{exact:true}).click();
 await page.locator(`#ceo-plan-sessions option[value="${first}-saved"]`).waitFor({state:'attached'});
 await page.locator('#ceo-plan-sessions').selectOption(first+'-saved');
 await page.waitForFunction(value=>document.querySelector('#ceo-plan-transcript').textContent.includes(value),first);
 delayed=stage(first);await page.locator('[data-floor="10"]').click();await delayed.started;
 await page.getByText('Connection, history & advanced workflow',{exact:true}).click();
 await page.locator('#company-id').fill(second);await page.locator('#watch-company').click();
 await page.locator(`#ceo-plan-sessions option[value="${second}-saved"]`).waitFor({state:'attached'});
 assert.equal(await page.locator('#ceo-plan-transcript').innerText(),'');
 const returned=page.waitForResponse(r=>new URL(r.url()).pathname.endsWith('/'+first+'/planning'));
 release();await returned;await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
 assert.deepEqual(await page.locator('#ceo-plan-sessions option').evaluateAll(options=>options.map(o=>o.value)),['',second+'-saved']);
 await page.locator('#ceo-plan-sessions').selectOption(second+'-saved');
 await page.waitForFunction(value=>document.querySelector('#ceo-plan-transcript').textContent.includes(value),second);
 assert.equal(await page.locator('#ceo-execution').isVisible(),false);
 assert.deepEqual(errors,[]);assert.deepEqual(blocked,[]);
 await writeFile(output+'/report.json',JSON.stringify({passed:true,scope:'Actual current building DOM with SIMULATED saved company/session records; no inference or execution.',history_loaded_on_connect:true,history_reloaded_on_company_change:true,old_transcript_cleared:true,late_old_company_history_discarded:true,errors,blocked},null,2)+'\n');
} finally {await browser.close();}
