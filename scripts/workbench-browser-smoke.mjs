// Built static files, phone-sized browser and mocked local harness. No inference or cloud calls.
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { createServer } from 'node:http';
import { createReadStream } from 'node:fs';
import { stat } from 'node:fs/promises';
import { dirname, extname, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium,devices } from '@playwright/test';
const root=resolve(dirname(fileURLToPath(import.meta.url)),'../dist');
const types={'.html':'text/html','.js':'text/javascript','.css':'text/css','.png':'image/png','.jpg':'image/jpeg','.ico':'image/x-icon'};
const server=createServer(async(req,res)=>{
 const pathname=new URL(req.url,'http://fixture').pathname.replace(/^\/office-preview(?=\/)/,'');
 const file=resolve(root,'.'+(pathname==='/'?'/index.html':pathname));
 if(!file.startsWith(root+sep)){res.writeHead(404).end();return;}
 try{if(!(await stat(file)).isFile())throw Error('missing');res.setHeader('Content-Type',types[extname(file)]||'application/octet-stream');createReadStream(file).pipe(res);}catch{res.writeHead(404).end();}
});
server.listen(0,'127.0.0.1');await once(server,'listening');
const origin=`http://127.0.0.1:${server.address().port}`;
const browser=await chromium.launch({headless:true,...(process.env.GENTS_PLAYWRIGHT_CHANNEL?{channel:process.env.GENTS_PLAYWRIGHT_CHANNEL}:{})});
const errors=[];let commands=[];let stopped=false;
const page=async options=>{const p=await browser.newPage(options);p.on('pageerror',e=>errors.push(e.message));return p;};
const apiFixture=async p=>p.route('**/api/**',async route=>{
 const {pathname}=new URL(route.request().url()),method=route.request().method();const respond=async json=>route.fulfill({json});
 if(pathname==='/api/config')return respond({company_mode:true,company_tools:true,local_only:true,local_task_router:true,auth:'fixture',agents:[]});
 if(pathname==='/api/companies/we-need-gents-lc')return respond({name:'Fixture Company',tiers:[],jobs:[],training:[],meetings:[],milestones:[]});
 if(pathname==='/api/runs')return respond({runs:[]});
 if(pathname==='/api/office/activity')return respond({available:true,sampled_at_ms:Date.now(),history:[],totals:{calls:2,errors:0},research:{enabled:true,phase:'watching'}});
 if(pathname==='/api/local/observatory')return respond({host:{memory_total_bytes:32*2**30,storage_available_bytes:180*2**30},metrics:{azure_cost:{status:'configured_snapshot',value:{amount:12.5,currency:'USD'},source:'Synthetic fixture',observed_at:Date.now()}}});
 if(pathname==='/api/local/tasks'&&method==='POST'){
  const payload=route.request().postDataJSON();commands.push(payload);
  if(payload.prompt==='Plan this fixture')return respond({route:'research',status:'requires_plan',reason:'Local research team requires operator approval.'});
  if(payload.prompt==='Wait here')return respond({id:'fixture-001',route:'direct',status:'running'});
  return respond({route:'direct',status:'done',cached:true,summary:'Exact local cache hit.',answer:'<think>Private fixture text</think>42'});
 }
 if(pathname==='/api/local/tasks/fixture-001/cancel'){stopped=true;return respond({status:'stopping'});}
 if(pathname==='/api/local/tasks/fixture-001')return respond({id:'fixture-001',route:'direct',status:stopped?'cancelled':'running'});
 return route.fulfill({status:404,json:{error:'No fixture endpoint'}});
});
try{
 const mobile=await page({...devices['iPhone 13'],viewport:{width:390,height:844}});
 const requests=[];mobile.on('request',request=>requests.push(request.url()));
 await mobile.goto(`${origin}/office-preview/?preview=1&autoconnect=1`);
 await mobile.locator('#task-summary').waitFor();
 assert.equal(await mobile.locator('#run').isDisabled(),true);assert.equal(await mobile.locator('#connect').isDisabled(),true);
 assert.equal(await mobile.locator('#page-building').isVisible(),false);
 assert.ok(requests.every(u=>!u.includes('/fullbody-')&&!u.includes('/floor-')),'avoid fetching room imagery until opened');
 const nav=await mobile.locator('#workspace-nav').boundingBox();assert.ok(nav.y>700&&nav.y+nav.height<=845,`fixed bottom nav ${JSON.stringify(nav)}`);
 const cdp=await mobile.context().newCDPSession(mobile);const touch=(type,touchPoints)=>cdp.send('Input.dispatchTouchEvent',{type,touchPoints});
 await touch('touchStart',[{x:330,y:155}]);await touch('touchMove',[{x:180,y:154}]);await touch('touchMove',[{x:62,y:155}]);await touch('touchEnd',[]);
 await mobile.locator('#page-building').waitFor();
 await mobile.waitForFunction(()=>document.querySelector('#office').gentLayout?.length===8);
 assert.deepEqual(await mobile.locator('#office').evaluate(c=>[...new Set(c.gentLayout.filter(x=>x.key==='CTO:router').map(x=>x.floor))]),[12]);
 await mobile.locator('[data-floor="12"]').click();
 await mobile.waitForFunction(()=>document.querySelector('#office').interiorDesign?.floor===12&&document.querySelector('#office').gentLayout?.some(c=>c.key==='CTO:router'));
 assert.deepEqual(await mobile.locator('#office').evaluate(c=>c.dashboardHits.map(s=>s.id)),['exception','capacity','benchmark','insights','docs']);
 await mobile.locator('.screen-controls [data-dashboard="docs"]').click();
 await mobile.getByRole('heading',{name:'SYSTEM DIAGRAM'}).waitFor();
 await mobile.getByRole('button',{name:'Close dashboard'}).click();
 await mobile.getByRole('tab',{name:'MCP & data'}).click();
 await mobile.locator('#page-mcp').waitFor();await mobile.locator('#inspect-mcp').click();
 await mobile.getByText('Catalog unavailable without a connected local harness.').waitFor();
 assert.ok(requests.every(u=>u.startsWith(origin)&&!u.includes('/api/')&&!u.includes('/mobile/status')),'public preview never contacts the harness');
 assert.equal(await mobile.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);
 if(process.env.GENTS_UI_SCREENSHOT)await mobile.screenshot({path:process.env.GENTS_UI_SCREENSHOT,fullPage:true});
 const desktop=await page({viewport:{width:1400,height:900}});
 await apiFixture(desktop);await desktop.goto(`${origin}/?autoconnect=1`);
 await desktop.waitForFunction(()=>document.querySelector('#signal-title')?.textContent==='CONNECTED');
 const run=async prompt=>{await desktop.locator('#task').fill(prompt);await desktop.locator('#run').click();};
 await run('Answer this fixture');await desktop.getByText('Direct · cached answer').waitFor();assert.equal(await desktop.locator('#direct-answer').textContent(),'42');
 await run('Wait here');await desktop.locator('#cancel').click();await desktop.getByText('Direct · cancelled').waitFor();assert.equal(stopped,true);
 await desktop.locator('#dod').fill('One approved plan');await run('Plan this fixture');
 await desktop.getByRole('button',{name:'Go to Building'}).click();
 assert.match(await desktop.locator('#ceo-plan-message').inputValue(),/Definition of done:\nOne approved plan/);
 assert.deepEqual(commands.at(-1),{prompt:'Plan this fixture',definition_of_done:['One approved plan']});
 await desktop.getByRole('tab',{name:'MCP & data'}).click();await desktop.getByText('CFO',{exact:true}).click();await desktop.getByRole('button',{name:'AZURE & SUBSCRIPTIONS'}).click();
 await desktop.getByText('12.5 USD').waitFor();assert.match(await desktop.locator('.office-dashboard').innerText(),/Subscriptions used by the project\s+Not connected/);
 await desktop.keyboard.press('Escape');assert.equal(await desktop.locator('.office-dashboard').isVisible(),false);
 assert.deepEqual(errors,[]);
 console.log('PASS: built workbench, private/local API fixtures, 390px touch swipe, no API calls in public preview, default CTO room and five screens, cancellation, cached direct answer, complex planning handoff, CFO data status, no overflow or page errors');
}finally{await browser.close();await new Promise(resolve=>server.close(resolve));}
