// Actual office DOM with explicitly simulated planning/factory responses.
// No model, job approval, policy installation or task execution is performed.
import assert from 'node:assert/strict';
import {chromium} from '@playwright/test';
import {mkdir,writeFile} from 'node:fs/promises';
const origin=process.env.GENTS_TEST_ORIGIN||'http://127.0.0.1:8788';
const output=process.env.GENTS_TEST_OUTPUT||'data/model-access-browser';
await mkdir(output,{recursive:true,mode:0o700});
const browser=await chromium.launch({headless:true});
try {
 const page=await browser.newPage(),errors=[],posts=[];page.on('pageerror',error=>errors.push(error.message));
 const session=crypto.randomUUID(),assessment=crypto.randomUUID(),actor='PM Gent';
 const models={vision:{profile_sha256:'a'.repeat(64),isolation_supported:true,profiles:[{model_id:'vision-fixture',label:'SIMULATED local vision',installed:true}]},transcription:{profile_sha256:'b'.repeat(64),profiles:[]}};
 const proposal={status:'ready',question:'',definition_of_done:['Report uncertainty from the local image review'],assignments:[{actor,task:'Review synthetic pixels',tools:['image_review'],acceptance:['Generated observations only']}],native_contracts:{sources:[],artifacts:[]}};
 const planning={id:session,revision:2,status:'ready',proposal,messages:[{role:'user',message:'SIMULATED local visual review.'}]};
 const grant={tools:['image_review','finish'],skills:[],memory_from:[]};
 await page.route('**/api/config',async route=>{
  const response=await route.fetch(),config=await response.json();
  await route.fulfill({json:{...config,model_access_review:true}});
 });
 await page.route('**/api/companies/**',async route=>{
  const request=route.request(),url=new URL(request.url()),body=request.method()==='POST'?request.postDataJSON():null;
  const reply=value=>route.fulfill({json:value});
  if(request.method()==='GET'&&url.pathname.endsWith('/planning'))return reply({sessions:[{id:session,status:'ready'}]});
  if(request.method()==='GET'&&url.pathname.endsWith('/planning/'+session))return reply(planning);
  if(request.method()==='GET'&&url.pathname.endsWith('/hardware'))return reply({effective_available_bytes:16*1024**3,model_tools:models});
  if(request.method()==='POST'&&url.pathname.endsWith('/tasks')&&body?.op==='usage')return route.continue();
  if(request.method()==='POST'&&url.pathname.includes('/architecture/')){
   posts.push('architecture');return reply({id:assessment,status:'ready_for_owner_review',request:body,recommendation:{architecture:'ordered',agent_count:1,rationale:'SIMULATED proposal'},review:{verdict:'accept',architecture:'ordered',agent_count:1,rationale:'SIMULATED review'}});
  }
  if(request.method()==='POST'&&url.pathname.endsWith('/prepare-guided')){
   posts.push('prepare');assert.deepEqual(body.model_access,{max_model_calls:8,allowed_vision_models:['vision-fixture'],vision_profile_sha256:'a'.repeat(64)});
   const draft={task:planning.messages[0].message,criteria:proposal.definition_of_done,intake:{idea:planning.messages[0].message,acceptance:proposal.definition_of_done.join('\n'),ceo_plan:proposal,artifact_bindings:[],...body.model_access},policy:{revision:1,master:actor,ceilings:{[actor]:grant},grants:{[actor]:grant}}};
   return reply({draft,blueprint:{architecture:{id:'flow'}},candidate_only:false,execution_authorized:false});
  }
  if(request.method()==='POST'&&body?.op==='intake'){
   posts.push('intake');return reply({jobs:[{run_id:body.run_id,digest:'c'.repeat(64),state:'draft',intake:body.intake}]});
  }
  if(request.method()==='POST'&&body?.op!=='status'){posts.push(`UNEXPECTED_MUTATION:${url.pathname}:${body?.op??'no-op'}`);return route.abort();}
  return route.continue();
 });
 await page.route('**/api/runs',route=>{if(route.request().method()==='POST'){posts.push('UNEXPECTED_RUN');return route.abort();}return route.continue();});
 await page.goto(origin+'/?autoconnect=1',{waitUntil:'networkidle'});
 await page.locator('[data-floor="10"]').click();
 await page.locator('#ceo-plan-sessions').selectOption(session);
 await page.locator('input[data-model-kind="vision"]').waitFor({state:'visible'});
 assert.equal(await page.locator('input[data-model-kind="vision"]').isChecked(),false);
 await page.getByRole('button',{name:'Ask CEO and local judge',exact:true}).click();
 await page.getByText('SIMULATED review',{exact:false}).waitFor();
 await page.locator('#ceo-data-classification').selectOption('synthetic');
 await page.locator('#ceo-model-call-limit').fill('8');
 await page.locator('#ceo-prepare').click();
 await page.getByText('Execution review unavailable: Select permitted local vision models before preparing execution',{exact:true}).waitFor();
 assert.deepEqual(posts,['architecture']);
 await page.locator('input[data-model-kind="vision"]').check();
 await page.locator('#ceo-prepare').click();
 await page.locator('#ceo-execution-consent-label').waitFor({state:'visible'});
 assert.match(await page.locator('#ceo-execution-summary').innerText(),/Local model-call ceiling: 8/);
 await page.locator('#ceo-execution-details > summary').click();
 assert.match(await page.locator('#ceo-execution-review').innerText(),/vision-fixture/);
 await page.locator('#ceo-execution-consent').check();
 assert.equal(await page.locator('#ceo-execute').isEnabled(),true);
 await page.locator('#ceo-model-call-limit').fill('9');
 assert.equal(await page.locator('#ceo-execute').isVisible(),false);
 assert.equal(await page.locator('#ceo-execution-consent').isChecked(),false);
 assert.deepEqual(posts,['architecture','prepare','intake']);assert.deepEqual(errors,[]);
 const proof={passed:true,scope:'Actual DOM; SIMULATED factory/planning/model metadata only. Explicit checkbox selection, frozen request, displayed allowance and edit invalidation. No actual grants or inference.',posts,actual_model_calls:0,actual_task_writes:0};
 await writeFile(output+'/report.json',JSON.stringify(proof,null,2)+'\n');console.log(JSON.stringify(proof));
} finally {await browser.close();}
