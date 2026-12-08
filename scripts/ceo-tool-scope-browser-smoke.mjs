// Actual harness and read-only DOM with explicitly synthetic saved conversations.
// No planning/model request, task approval or runtime permission is installed.
import assert from 'node:assert/strict';
import {mkdir,writeFile} from 'node:fs/promises';
import {chromium} from '@playwright/test';
const [origin,company,restricted,unrestricted,output]=process.argv.slice(2);
assert.equal(new URL(origin).hostname,'127.0.0.1');assert.ok(company?.startsWith('tool-scope-fixture-'));
assert.ok(restricted&&unrestricted&&output);
await mkdir(output,{recursive:true,mode:0o700});
const browser=await chromium.launch({headless:true});let page;
try {
 page=await browser.newPage({viewport:{width:1600,height:1100}});const errors=[],blocked=[];
 page.on('pageerror',e=>errors.push(e.message));
 await page.route('**/*',route=>{
  const request=route.request();
  if(!request.url().startsWith(origin+'/')&&!request.url().startsWith('data:')){blocked.push('external');return route.abort();}
  if(request.method()==='POST'&&!['status','usage'].includes(request.postDataJSON()?.op)){blocked.push('mutation');return route.abort();}
  return route.continue();
 });
 await page.goto(origin+'/',{waitUntil:'networkidle'});
 await page.locator('.connection-settings > summary').click();
 // The company selector is revealed after connection. Set only this fixture's
 // existing input value before connecting, as the native progress probe does.
 await page.locator('#company-id').evaluate((input,value)=>{input.value=value;},company);
 await page.locator('#connect').click();
 await page.waitForFunction(()=>document.querySelector('#status').textContent.startsWith('Connected'));
 const sessions=await (await page.request.get(origin+'/api/companies/'+company+'/planning')).json();
 assert.ok(sessions.sessions.some(s=>s.id===restricted)&&sessions.sessions.some(s=>s.id===unrestricted));
 await page.locator('[data-floor="10"]').click();
 await page.locator('#ceo-tool-scope').waitFor({state:'visible'});
 await page.locator('#ceo-plan-new').click();
 await page.locator('#ceo-tool-scope > summary').click();
 assert.equal(await page.locator('#ceo-tool-limit').isChecked(),false);
 await page.locator('#ceo-tool-limit').check();
 const offered=await page.locator('#ceo-tool-choices option').evaluateAll(options=>options.map(option=>option.value));
 for(const capability of ['web_search','web_read','source_read','ask_user'])assert.ok(offered.includes(capability),capability);
 for(const capability of ['browser','email_send','shell','source_patch','model_download'])assert.ok(!offered.includes(capability),capability);
 await page.locator('#ceo-tool-choices').selectOption(['public_capture:page','image_asset:crop']);
 assert.deepEqual(await page.locator('#ceo-tool-choices').evaluate(select=>[...select.selectedOptions].map(o=>o.value).sort()),['image_asset:crop','public_capture:page']);
 await page.locator('#ceo-plan-sessions').selectOption(restricted);
 await page.waitForFunction(()=>document.querySelector('#ceo-tool-limit').disabled&&document.querySelector('#ceo-tool-limit').checked);
 assert.deepEqual(await page.locator('#ceo-tool-choices').evaluate(select=>[...select.selectedOptions].map(o=>o.value)),['public_capture:page']);
 await page.locator('#ceo-plan-sessions').selectOption(unrestricted);
 await page.waitForFunction(()=>document.querySelector('#ceo-tool-limit').disabled&&!document.querySelector('#ceo-tool-limit').checked);
 assert.equal(await page.locator('#ceo-tool-choices').evaluate(select=>select.selectedOptions.length),0);
 await page.locator('#ceo-plan-new').click();await page.locator('#ceo-tool-limit').check();
 assert.equal(await page.locator('#ceo-tool-limit').isEnabled(),true);
 assert.equal(await page.locator('#ceo-tool-choices').evaluate(select=>select.selectedOptions.length),0);
 await page.locator('#ceo-tool-choices').selectOption(['public_capture:page']);
 await Promise.all([page.waitForResponse(response=>response.url()===origin+'/api/config'),page.locator('#connect').click()]);
 await page.waitForFunction(()=>!document.querySelector('#ceo-tool-limit').checked);
 assert.equal(await page.locator('#ceo-tool-choices').evaluate(select=>select.selectedOptions.length),0);
 await page.locator('#ceo-tool-limit').check();
 await page.locator('#ceo-tool-scope').screenshot({path:output+'/tool-ceiling.png'});
 assert.deepEqual(errors,[]);assert.deepEqual(blocked,[]);
 const proof={passed:true,scope:'Actual harness/DOM; explicitly synthetic saved planning conversations. No model/task/policy execution.',reviewed_broker_capabilities_visible:true,unreviewed_broker_actions_not_offered:true,restored_exact_scope:true,unrestricted_session_clears_stale_scope:true,new_conversation_resets_scope:true,reconnection_resets_scope:true,explicit_empty_selection:true,mutation_requests:0,actual_model_calls:0,page_errors:errors};
 await writeFile(output+'/report.json',JSON.stringify(proof,null,2)+'\n');console.log(JSON.stringify(proof));
}catch(error){await writeFile(output+'/failure.json',JSON.stringify({passed:false,error:String(error)})+'\n');await page?.screenshot({path:output+'/failure.png'});throw error;}
finally {await browser.close();}
