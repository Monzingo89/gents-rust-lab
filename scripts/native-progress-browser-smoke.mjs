// Read-only live observer for the explicit native ASR component trial. No route
// fulfillment, progress injection, task approval or tool/model dispatch here.
import assert from 'node:assert/strict';
import {writeFile,mkdir} from 'node:fs/promises';
import {chromium} from '@playwright/test';
import {projectEvent} from './company-events.mjs';
import {preferredRoom} from '../web/assets/tower-layout.js';
const [origin,company,run,output]=process.argv.slice(2);
assert.equal(new URL(origin).hostname,'127.0.0.1');assert.ok(company?.startsWith('native-progress-'));assert.ok(run&&output);
await mkdir(output,{recursive:true,mode:0o700});
const browser=await chromium.launch({headless:true});let page;
try {
 page=await browser.newPage({viewport:{width:1600,height:1100}});
 const errors=[],blocked=[];page.on('pageerror',e=>errors.push(e.message));
 await page.addInitScript(()=>{
  window.__nativePhaseLabels=new Set();const original=CanvasRenderingContext2D.prototype.fillText;
  CanvasRenderingContext2D.prototype.fillText=function(text,...args){if(this.canvas.id==='office')window.__nativePhaseLabels.add(String(text));return original.call(this,text,...args);};
 });
 await page.route('**/*',route=>{
  const r=route.request(),url=r.url();
  if(!url.startsWith(origin+'/')&&!url.startsWith('data:')){blocked.push('external');return route.abort();}
  if(r.method()==='POST'&&!['status','usage'].includes(r.postDataJSON()?.op)){blocked.push('mutation');return route.abort();}
  return route.continue();
 });
 await page.goto(origin+'/',{waitUntil:'networkidle'});
 await page.locator('#company-id').evaluate((input,value)=>{input.value=value;},company);
 await page.locator('.connection-settings > summary').click();await page.locator('#connect').click();
 await page.waitForFunction(id=>document.querySelector('#run-info').textContent.includes(id),run);
 const [floor]=preferredRoom({id:'Engineer Gent',role:'worker'});
 await page.locator(`[data-floor="${floor}"]`).click();
 await page.waitForFunction(floor=>document.querySelector('#office').interiorDesign?.floor===floor,floor);
 await writeFile(output+'/browser-ready.json',JSON.stringify({ready:true,company,run,origin,pid:process.pid,actual_ui:true,read_only:true})+'\n');
 await Promise.race([
  page.waitForFunction(()=>[...window.__nativePhaseLabels].some(label=>label.includes('Transcribing')),{},{timeout:180000}),
  page.waitForFunction(()=>document.querySelector('#status').textContent.includes('Run interrupted'),{},{timeout:180000}).then(()=>{throw Error('UI stopped without rendering the real transcription phase');}),
 ]);
 const working=await page.locator('#office').evaluate(c=>c.gentLayout.filter(s=>!s.resting&&!s.preview));
 assert.equal(working.length,1);assert.match(working[0].key,/engineer/i);assert.equal(working[0].touring,false);
 await page.locator('#office').screenshot({path:output+'/native-working.png'});
 await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('Run interrupted'),{},{timeout:180000});
 const final=await (await page.request.get(origin+'/api/runs/'+run)).json();
 const phases=final.events.filter(e=>e.kind==='native_inference_progress');
 assert.deepEqual(phases.map(e=>JSON.parse(e.message).stage),['decode_started','model_loading','inference_started','inference_completed']);
 assert.equal(new Set(phases.map(e=>e.call_id)).size,1);assert.ok(phases.every(e=>e.run_id===run&&e.agent==='Engineer Gent'&&!e.reply));
 assert.ok(final.events.every(e=>!['completed','call_completed'].includes(e.kind)));
 await page.locator('[data-floor="4"]').click();
 await page.waitForFunction(key=>document.querySelector('#office').gentLayout?.some(s=>s.key===key&&s.resting&&!s.preview),working[0].key);
 await page.waitForFunction(()=>document.querySelector('#office').gentLayout?.every(s=>s.resting||s.preview));
 await page.locator('#office').screenshot({path:output+'/native-stopped.png'});
 const terminal=phases.map(e=>projectEvent(e));assert.ok(terminal.every(e=>e.tool==='audio_transcribe'&&e.model&&e.source_audit_seq>0));
 assert.ok(terminal.every(e=>!Object.hasOwn(e,'transcript')&&!Object.hasOwn(e,'reply')));assert.deepEqual(errors,[]);assert.deepEqual(blocked,[]);
 const proof={passed:true,scope:'Actual live native ASR phase events and read-only office rendering; synthetic control-plane scaffold, not CEO/task/speech qualification',working_actor:working[0].key,phase_labels:await page.evaluate(()=>[...window.__nativePhaseLabels].filter(t=>/Transcribing|Decoding|Loading/.test(t))),terminal_events:terminal,mutation_requests:0,simulated_progress_events:0,page_errors:errors,full_goal_qualified:false};
 await writeFile(output+'/browser-report.json',JSON.stringify(proof,null,2)+'\n');console.log(JSON.stringify(proof));
} catch(error) {
 const proof={passed:false,error:String(error),scope:'Live native ASR observer; no simulated progress'};await writeFile(output+'/browser-report.json',JSON.stringify(proof,null,2)+'\n');await page?.screenshot({path:output+'/browser-failure.png'});throw error;
} finally {await browser.close();}
