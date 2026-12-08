// Actual building DOM; intercepted SIMULATED plans, no inference or approval.
import assert from 'node:assert/strict';
import {mkdir,writeFile} from 'node:fs/promises';
import {chromium} from '@playwright/test';
const [origin,output]=process.argv.slice(2);assert.equal(new URL(origin).hostname,'127.0.0.1');await mkdir(output,{recursive:true,mode:0o700});
const browser=await chromium.launch({executablePath:chromium.executablePath(),headless:true});const proof=[];
try{for(const {enabled,optIn} of [{enabled:true,optIn:false},{enabled:true,optIn:true},{enabled:false,optIn:false}]){
 const context=await browser.newContext(),page=await context.newPage(),calls=[],errors=[],blocked=[];const company='adaptive-ui-fixture';let delayed=false,latePosts=0,releaseLate,lateSeen;const staged=new Promise(resolve=>{lateSeen=resolve;}),pending=new Promise(resolve=>{releaseLate=resolve;});
 page.on('pageerror',error=>errors.push(error.message));
 await page.route('**/*',async route=>{
  const request=route.request(),url=new URL(request.url());if(url.origin!==origin){blocked.push('external');return route.abort();}
  const body=request.method()==='POST'?request.postDataJSON():null;
  if(url.pathname==='/api/config'){const response=await route.fetch(),config=await response.json();delete config.adaptive_initial_planning;delete config.planning_intake; // This fixture preserves the pre-intake wire contract.
if(enabled)config.adaptive_initial_planning=true;return route.fulfill({json:config});}
  if(url.pathname==='/api/companies/'+company&&body?.op==='status')return route.fulfill({json:{name:'SIMULATED company',tiers:[],events:[],jobs:[],training:[],milestones:[],meetings:[]}});
  if(request.method()==='GET'&&url.pathname.endsWith('/planning'))return route.fulfill({json:{sessions:[]}});
  if(request.method()==='POST'&&url.pathname.includes('/planning/')){
   if(delayed){assert.equal(body.expected_revision,0);assert.equal(body.initial_planning,'adaptive');latePosts++;lateSeen();await pending;return route.fulfill({json:{id:url.pathname.split('/').at(-1),revision:1,status:'question',initial_planning:'adaptive',messages:[{role:'ceo',message:'SIMULATED PRIVATE LATE REPLY'}],policy_installed:false,tools_executed:false}});}
   assert.equal(body.expected_revision,calls.length);assert.equal(body.task_input?.original_ask??calls[0].message,'SIMULATED initial task');
   if(enabled&&optIn&&calls.length===0)assert.equal(body.initial_planning,'adaptive');else assert.equal(Object.hasOwn(body,'initial_planning'),false);
   if(calls.length===0)assert.deepEqual(body.task_input.proposed_acceptance,[]);
   calls.push(body);return route.fulfill({json:{id:url.pathname.split('/').at(-1),revision:calls.length,status:'question',messages:[{role:'user',message:'SIMULATED initial task'},{role:'ceo',message:'SIMULATED essential question'}],policy_installed:false,tools_executed:false,...(calls[0].initial_planning?{initial_planning:calls[0].initial_planning}:{})}});
  }
  if(request.method()==='POST'&&!['status','usage'].includes(body?.op)){blocked.push(url.pathname);return route.abort();}
  return route.continue();
 });
 await page.goto(origin+'/',{waitUntil:'networkidle'});await page.locator('.connection-settings > summary').click();await page.locator('#company-id').evaluate((input,value)=>{input.value=value;},company);await page.locator('#connect').click();await page.waitForFunction(()=>document.querySelector('#status').textContent.startsWith('Connected'));await page.locator('[data-floor="10"]').click();await page.locator('#ceo-plan-new').click();assert.equal(await page.locator('#ceo-adaptive-initial').isChecked(),false);assert.equal(await page.locator('#ceo-adaptive-initial').isVisible(),enabled);if(optIn)await page.locator('#ceo-adaptive-initial').check();
 for(const message of ['SIMULATED initial task','SIMULATED clarification']){await page.locator('#ceo-plan-message').fill(message);await page.locator('#ceo-plan-send').click();await page.waitForFunction(n=>document.querySelector('#ceo-plan-message').value===''&&document.querySelector('#ceo-plan-status').textContent.includes('question'),calls.length);}
 assert.equal(calls.length,2);assert.equal(await page.locator('#ceo-execute').isVisible(),false);assert.deepEqual(errors,[]);assert.deepEqual(blocked,[]);await page.locator('#ceo-plan-new').click();assert.equal(await page.locator('#ceo-adaptive-initial').isChecked(),false);assert.equal(await page.locator('#ceo-adaptive-initial').isDisabled(),false);if(enabled&&optIn){await page.locator('#ceo-adaptive-initial').check();await page.locator('#ceo-plan-message').fill('SIMULATED LATE TASK');delayed=true;await page.locator('#ceo-plan-send').click();await staged;await page.getByText('Microsoft Entra sign-in',{exact:true}).click();await page.locator('#token').fill('SIMULATED changed authentication');await page.locator('#token').dispatchEvent('change');const resetBeforeReply=!(await page.locator('#ceo-adaptive-initial').isChecked());const returned=page.waitForResponse(response=>response.request().method()==='POST'&&new URL(response.url()).pathname.includes('/planning/'));releaseLate();await returned;await page.waitForFunction(()=>!document.querySelector('#ceo-plan-send').disabled);assert.equal(await page.locator('#ceo-plan-transcript').innerText(),'');assert.equal(await page.locator('#ceo-adaptive-initial').isChecked(),false);assert.equal(resetBeforeReply,true);assert.equal(latePosts,1);}
 proof.push({advertised:enabled,opt_in:optIn,late_reply_after_authentication_ignored:latePosts===1,posts:calls.length,first_mode:calls[0].initial_planning??null,later_mode_absent:!Object.hasOwn(calls[1],'initial_planning'),no_approval:true,page_errors:errors});await context.close();
}await writeFile(output+'/report.json',JSON.stringify({passed:true,scope:'Actual building DOM with explicitly simulated planning replies; no task inference or execution.',cases:proof},null,2)+'\n');}finally{await browser.close();}
