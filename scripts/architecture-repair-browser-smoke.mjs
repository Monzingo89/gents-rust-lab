// Actual building DOM with simulated reviews and planning replies. No inference
// or task approval: every planning/review mutation is intercepted below.
import assert from 'node:assert/strict';
import {mkdir,writeFile} from 'node:fs/promises';
import {chromium} from '@playwright/test';
const [origin,output]=process.argv.slice(2);
assert.equal(new URL(origin).hostname,'127.0.0.1');assert.ok(output);
await mkdir(output,{recursive:true,mode:0o700});
const browser=await chromium.launch({executablePath:chromium.executablePath(),headless:true});let page;
try{
 page=await browser.newPage({viewport:{width:1600,height:1100}});
 const errors=[],blocked=[],repairs=[];let reviews=0,releaseReply,repairSeen;
 const delayedReply=new Promise(resolve=>{releaseReply=resolve;});
 const repairStaged=new Promise(resolve=>{repairSeen=resolve;});
 const company='architecture-repair-fixture',sessions=['repair-lost','repair-returned','repair-stale','coverage-missing'];
 const planning=id=>({id,revision:2,status:'ready',proposal:{status:'ready',question:'',assignments:[],definition_of_done:['SIMULATED unchanged criterion']},messages:[{role:'user',message:'SIMULATED original task'}]});
 page.on('pageerror',error=>errors.push(error.message));
 await page.route('**/*',async route=>{
  const request=route.request(),url=new URL(request.url());
  if(!request.url().startsWith(origin+'/')){blocked.push('external');return route.abort();}
  const body=request.method()==='POST'?request.postDataJSON():null;
  if(url.pathname==='/api/companies/'+company&&body?.op==='status')return route.fulfill({json:{name:'SIMULATED repair fixture',tiers:[],events:[],jobs:[],training:[],milestones:[],meetings:[]}});
  if(url.pathname.endsWith('/hardware'))return route.fulfill({json:{memory:{host_total_bytes:16*1024**3}}});
  if(request.method()==='GET'&&url.pathname.endsWith('/planning'))return route.fulfill({json:{sessions:sessions.map(id=>({id,status:'ready'}))}});
  const session=sessions.find(id=>url.pathname.endsWith('/planning/'+id));
  if(session&&request.method()==='GET')return route.fulfill({json:planning(session)});
  if(request.method()==='POST'&&url.pathname.includes('/architecture/')){
   reviews++;const current=url.pathname.split('/planning/')[1].split('/')[0];
   const missing=current===sessions[3];
   return route.fulfill({json:{id:'simulated-review-'+reviews,planning_id:current,request:body,status:missing?'review_required':reviews===1?'ready_for_owner_review':'staffing_review_required',context:{proposal:{definition_of_done:['SIMULATED unchanged criterion'],assignments:[{actor:'SIMULATED writer'}]}},plan_review:{coverage_required:true,coverage_complete:!missing},recommendation:{architecture:'ordered',agent_count:1,rationale:'SIMULATED CEO recommendation'},review:{verdict:missing||reviews===1?'accept':'revise',architecture:'ordered',agent_count:1,rationale:'SIMULATED independent review',coverage:[{criterion:0,stages:missing?[]:[0],status:missing?'missing':'covered'}]},execution_authorized:false,task_accepted:false}});
  }
  if(session&&request.method()==='POST'){
   repairs.push({session,body});assert.equal(body.expected_revision,2);assert.equal(body.message_kind,'planning_repair');
   assert.deepEqual(Object.keys(body).sort(),['expected_revision','message','message_kind']);
   if(session===sessions[0])return route.abort();
   if(session===sessions[2]){repairSeen();await delayedReply;}
   return route.fulfill({json:{...planning(session),revision:3,messages:[...planning(session).messages,{role:'user',kind:'planning_repair',message:body.message}]}});
  }
  if(request.method()==='POST'&&!['status','usage'].includes(body?.op)){blocked.push(url.pathname);return route.abort();}
  return route.continue();
 });
 await page.goto(origin+'/',{waitUntil:'networkidle'});
 await page.locator('.connection-settings > summary').click();
 await page.locator('#company-id').evaluate((input,value)=>{input.value=value;},company);
 await page.locator('#connect').click();
 await page.waitForFunction(()=>document.querySelector('#status').textContent.startsWith('Connected'));
 await page.locator('[data-floor="10"]').click();
 await page.locator('#ceo-plan-sessions').selectOption(sessions[0]);
 const review=page.getByRole('button',{name:'Ask CEO and local judge',exact:true}),repair=page.getByRole('button',{name:'Revise with CEO',exact:true});
 await review.click();await page.getByText('SIMULATED independent review',{exact:false}).waitFor();assert.equal(await repair.isVisible(),false);
 await page.getByText('The judge mapped every frozen criterion to proposed stages.',{exact:false}).waitFor();
 await page.getByText('SIMULATED unchanged criterion · covered · SIMULATED writer',{exact:true}).waitFor();
 await review.click();await repair.waitFor({state:'visible'});
 await repair.evaluate(button=>{button.click();button.click();});
 await page.getByText('Repair response unavailable.',{exact:false}).waitFor();
 assert.equal(await repair.isDisabled(),true);assert.equal(repairs.length,1);
 await page.locator('#ceo-plan-sessions').selectOption(sessions[1]);await repair.waitFor({state:'hidden'});assert.equal(await repair.isVisible(),false);
 await review.click();await repair.waitFor({state:'visible'});await repair.click();
 await page.waitForFunction(()=>document.querySelector('#ceo-plan-status').textContent.includes('· ready')&&document.querySelector('#ceo-plan-transcript').textContent.includes('Planning repair feedback'));
 assert.equal(repairs.length,2);assert.equal(await repair.isVisible(),false);assert.equal(await page.locator('#ceo-execute').isVisible(),false);
 await page.locator('#ceo-plan-transcript').screenshot({path:output+'/repair-transcript.png'});
 await page.locator('#ceo-plan-sessions').selectOption(sessions[3]);
 await review.click();await repair.waitFor({state:'visible'});
 await page.getByText('Criterion coverage is missing or incomplete.',{exact:false}).waitFor();
 await page.getByText('SIMULATED unchanged criterion · missing · No stage identified',{exact:true}).waitFor();
 assert.equal(await page.locator('#ceo-execute').isVisible(),false);
 await page.locator('#ceo-plan-sessions').selectOption(sessions[2]);
 await page.waitForFunction(()=>document.querySelector('#ceo-plan-status').textContent.includes('Session repair-stale'));
 await review.click();await repair.waitFor({state:'visible'});await repair.click();
 await repairStaged;
 assert.equal(repairs.length,3);
 await page.getByText('Microsoft Entra sign-in',{exact:true}).click();
 await page.locator('#token').fill('SIMULATED changed authentication');await page.locator('#token').dispatchEvent('change');assert.equal(await repair.isVisible(),false);
 const returned=page.waitForResponse(response=>response.request().method()==='POST'&&new URL(response.url()).pathname.endsWith('/planning/'+sessions[2]));
 releaseReply();
 await returned;await page.waitForFunction(()=>!document.querySelector('#ceo-plan-send').disabled);
 assert.equal(await page.locator('#ceo-plan-transcript').innerText(),'');assert.equal(await page.locator('#ceo-execute').isVisible(),false);
 assert.deepEqual(errors,[]);assert.deepEqual(blocked,[]);
 const proof={passed:true,scope:'Actual building DOM with SIMULATED architecture/planning replies; no inference, permission installation, task approval or execution.',repair_posts:repairs.length,lost_reply_not_replayed:true,double_click_dispatched_once:true,accepted_review_has_no_repair:true,complete_criterion_mapping_visible:true,missing_criterion_mapping_visible:true,missing_coverage_has_no_execution:true,new_revision_needs_new_review:true,late_reply_after_authentication_change_ignored:true,original_requirement_fields_not_resubmitted:true,page_errors:errors};
 await writeFile(output+'/report.json',JSON.stringify(proof,null,2)+'\n');console.log(JSON.stringify(proof));
}catch(error){await writeFile(output+'/failure.json',JSON.stringify({passed:false,error:String(error)})+'\n');await page?.screenshot({path:output+'/failure.png'});throw error;}
finally{await browser.close();}
