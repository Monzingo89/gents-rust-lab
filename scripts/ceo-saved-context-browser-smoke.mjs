// Actual DOM, explicitly SIMULATED saved replies. No model or task dispatch.
import assert from 'node:assert/strict';
import {mkdir,writeFile} from 'node:fs/promises';
import {chromium} from '@playwright/test';
const [origin,output]=process.argv.slice(2);assert.equal(new URL(origin).hostname,'127.0.0.1');await mkdir(output,{recursive:true,mode:0o700});
const browser=await chromium.launch({executablePath:chromium.executablePath(),headless:true});
try{
 for(const scenario of ['planning_success','planning_error','assessment_error']){
  const page=await browser.newPage(),errors=[],blocked=[],marker='SIMULATED PRIVATE SAVED '+scenario;
  let release,seen;const staged=new Promise(resolve=>{seen=resolve;}),pending=new Promise(resolve=>{release=resolve;});
  page.on('pageerror',error=>errors.push(error.message));
  const session={id:'saved',revision:1,status:'ready',proposal:{status:'ready',question:'',definition_of_done:['SIMULATED criterion'],assignments:[],native_contracts:{sources:[],artifacts:[]}},messages:[{role:'ceo',message:marker}],...(scenario==='assessment_error'?{continuation:{latest_assessment:'review'}}:{})};
  await page.route('**/*',async route=>{
   const request=route.request(),url=new URL(request.url());if(url.origin!==origin){blocked.push('external');return route.abort();}
   const body=request.method()==='POST'?request.postDataJSON():null;
   if(url.pathname==='/api/config'){const response=await route.fetch();return route.fulfill({json:{...await response.json(),planning_continuation:true}});}
   if(url.pathname==='/api/companies/saved-context-fixture'&&body?.op==='status')return route.fulfill({json:{name:'SIMULATED company',tiers:[],events:[],jobs:[],training:[],milestones:[],meetings:[]}});
   if(request.method()==='GET'&&url.pathname.endsWith('/planning'))return route.fulfill({json:{sessions:[{id:'saved',status:'ready'}]}});
   if(url.pathname.endsWith('/planning/saved')&&request.method()==='GET'){
    if(scenario==='assessment_error')return route.fulfill({json:session});
    seen();await pending;return route.fulfill({status:scenario==='planning_error'?400:200,json:scenario==='planning_error'?{error:marker}:session});
   }
   if(url.pathname.endsWith('/architecture/review')){seen();await pending;return route.fulfill({status:400,json:{error:marker}});}
   if(request.method()==='POST'&&!['status','usage'].includes(body?.op)){blocked.push(url.pathname);return route.abort();}
   return route.continue();
  });
  await page.goto(origin+'/',{waitUntil:'networkidle'});await page.locator('.connection-settings > summary').click();await page.locator('#company-id').evaluate(input=>{input.value='saved-context-fixture';});await page.locator('#connect').click();await page.waitForFunction(()=>document.querySelector('#status').textContent.startsWith('Connected'));await page.locator('[data-floor="10"]').click();
  await page.locator('#ceo-plan-sessions').selectOption('saved');await staged;
  await page.getByText('Microsoft Entra sign-in',{exact:true}).click();
  // Reset twice, restoring the same credential value: value equality alone
  // must not resurrect a response admitted before the context was cleared.
  for(const value of ['SIMULATED changed authentication','']){await page.locator('#token').fill(value);await page.locator('#token').dispatchEvent('change');}
  const returned=page.waitForResponse(response=>response.request().method()==='GET'&&new URL(response.url()).pathname.endsWith(scenario==='assessment_error'?'/architecture/review':'/planning/saved'));
  release();await (await returned).finished();await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
  assert.equal(await page.locator('#ceo-plan-transcript').innerText(),'');assert.equal((await page.locator('body').innerText()).includes(marker),false,scenario);assert.equal(await page.locator('#ceo-execution').isVisible(),false);assert.deepEqual(errors,[]);assert.deepEqual(blocked,[]);await page.close();
 }
 await writeFile(output+'/report.json',JSON.stringify({passed:true,scope:'Actual DOM with SIMULATED saved responses; no inference, task or permission mutation.',cases:3,late_planning_success_ignored:true,late_planning_and_assessment_errors_ignored:true,authentication_reset_and_restore_does_not_revive_old_reply:true})+'\n');
}catch(error){await writeFile(output+'/failure.json',JSON.stringify({passed:false,error:String(error)})+'\n');throw error;}finally{await browser.close();}
