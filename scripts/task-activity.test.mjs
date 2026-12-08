import test from 'node:test';
import {nativeInferenceActivity,runPollDelay} from '../web/assets/task-activity.js';

test('native decode/loading/inference phases animate only until actual inference ends or stops',()=>{
 const call='12345678-1234-4234-8234-123456789abc';
 const make=stage=>({kind:'native_inference_progress',call_id:call,message:JSON.stringify({call_id:call,tool:'audio_transcribe',stage,elapsed_ms:1,generated_unverified:true,task_completion_established:false})});
 for(const phase of ['decode_started','model_loading','inference_started'])assert.equal(nativeInferenceActivity(make(phase)).active,true);
 const done=nativeInferenceActivity(make('inference_completed'));assert.equal(done.active,false);assert.match(done.label,/unverified/);assert.ok(!Object.hasOwn(done,'provider_cost_usd'));
 assert.equal(nativeInferenceActivity(make('imaginary_completed')),null);
 assert.equal(nativeInferenceActivity({...make('inference_started'),call_id:'another-call'}),null);
 const forged=make('inference_started');forged.message=forged.message.replace('"task_completion_established":false','"task_completion_established":true');assert.equal(nativeInferenceActivity(forged),null);
 for(const status of ['cancelled','stopped'])assert.equal(nativeInferenceActivity({kind:'native_inference_stopped',call_id:call,message:JSON.stringify({tool:'audio_transcribe',status,task_completion_established:false})}).active,false);
 assert.equal(nativeInferenceActivity({kind:'native_inference_progress',call_id:call,message:'not JSON'}),null);
 for(const body of ['null','true','[]'])assert.equal(nativeInferenceActivity({kind:'native_inference_progress',call_id:call,message:body}),null);
 assert.equal(runPollDelay([]),1500);
 assert.equal(runPollDelay([make('inference_started')]),200);
 assert.equal(runPollDelay([make('inference_started'),make('inference_completed')]),1500);
 assert.equal(runPollDelay([make('inference_started'),{kind:'native_inference_stopped',call_id:call,message:JSON.stringify({tool:'audio_transcribe',status:'stopped',task_completion_established:false})}]),1500);
});
import assert from 'node:assert/strict';
import {taskActivity,currentTaskActivity,currentTaskUsage,ceoPlanningActivity} from '../web/assets/task-activity.js';
import {screenDefinitions,screenValue,dashboardDetail} from '../web/assets/office-dashboards.js';
const task='190f3065-d78d-4575-a335-fc36822c39ad',job='b53b850b-640f-4fc4-9df9-b3cdf2e23eaf';
test('only current scoped persisted CEO requests animate planning, and terminal events stop it',()=>{
 const context={origin:'http://127.0.0.1:8788',company:'one',connected:true};
 const observation={...context,observed_at_ms:1000,events:[{run_id:task,seq:1,kind:'ceo_inference_requested'}]};
 assert.equal(ceoPlanningActivity(observation,task,context,1001).active,true);
 assert.equal(ceoPlanningActivity(observation,job,context,1001),null);
 assert.equal(ceoPlanningActivity(observation,task,{...context,company:'two'},1001),null);
 assert.equal(ceoPlanningActivity(observation,task,{...context,connected:false},1001),null);
 assert.equal(ceoPlanningActivity(observation,task,context,17000).active,false);
 observation.events.push({run_id:task,seq:2,kind:'ceo_planning_completed'});
 assert.equal(ceoPlanningActivity(observation,task,context,1001),null);
});
test('host requests animate task monitoring without fabricating actual inference or known usage',()=>{
 const activity=taskActivity({task_id:task,status:'running',progress:{job_id:job,phase:'model_request_pending',model_dispatches:2,model_returns:1,pending_model_requests:1},measurements:{generative_model_calls:null,input_tokens:null,provider_cost_usd:null}});
 assert.equal(activity.active,true);assert.equal(activity.label,'Model request pending');
 assert.equal(activity.model_dispatches,2);assert.equal(activity.generative_model_calls,null);assert.equal(activity.provider_cost_usd,null);
 for(const status of ['cancelled','interrupted','failed','evidence_invalidated','generated']){
  const stopped=taskActivity({task_id:task,status,progress:{phase:'model_request_pending',pending_model_requests:1}});
  assert.equal(stopped.active,false);assert.equal(stopped.pending_model_requests,0);
  assert.notEqual(stopped.label,'Model request pending');
 }
 assert.equal(taskActivity({task_id:'not-a-task',status:'running'}),null);
});
test('stale, disconnected, different-company or different-origin views cannot keep an actor busy',()=>{
 const value={...taskActivity({task_id:task,status:'running'}),observed_at_ms:1000,origin:'http://127.0.0.1:8788',company:'one'};
 const context={origin:value.origin,company:'one',connected:true};
 assert.equal(currentTaskActivity(value,context,1001).active,true);
 assert.equal(currentTaskActivity(value,context,17000).active,false);
 assert.equal(currentTaskActivity(value,context,999).stale,true);
 for(const change of [{company:'two'},{origin:'http://127.0.0.1:9999'},{connected:false}])assert.equal(currentTaskActivity(value,{...context,...change},1001),null);
});
test('CEO task screen and CFO detail keep selected-task usage distinct from journal totals',()=>{
 const taskScreen=screenDefinitions(10).find(s=>s.id==='task'),budget=screenDefinitions(5).find(s=>s.id==='budget');
 assert.equal(screenValue(taskScreen,{available:true}),'NO SELECTED TASK');
 const snapshot={available:true,task:{label:'Model request pending',task_id:task,generative_model_calls:null,model_dispatches:1,provider_cost_usd:null},totals:{provider_cost_usd:0}};
 assert.equal(screenValue(taskScreen,snapshot),'Model request pending');
 assert.equal(screenValue(budget,snapshot),'$0.0000');
 const detail=dashboardDetail(budget,snapshot);
 assert.ok(detail.facts.some(s=>s.includes('Selected task:')));
 assert.ok(detail.facts.some(s=>s.includes('Selected task provider cost: unknown')));
});
test('CFO company receipts remain distinct from legacy totals and disappear outside current scope',()=>{
 const budget=screenDefinitions(9)[0],context={company:'one',origin:'http://127.0.0.1:8788',connected:true};
 const value={...context,observed_at_ms:1000,sampled_at_ms:1000,provider_cost_usd:0,generative_model_calls:2,input_tokens:30,output_tokens:4,observed_native_replies:2,unresolved_workflow_requests:0,grounded_jobs_without_receipt:0,coverage_complete:true,scope:'Retained company receipts only'};
 const snapshot={available:true,totals:{provider_cost_usd:25},task_usage:currentTaskUsage(value,context,1001)};
 assert.equal(screenValue(budget,snapshot),'$0.0000');
 const detail=dashboardDetail(budget,snapshot);
 assert.ok(detail.facts.includes('Recorded provider cost: $25.0000'));
 assert.ok(detail.facts.includes('Company task provider cost: $0.0000'));
 assert.ok(detail.facts.includes('Company task tokens: 30 input / 4 output'));
 assert.equal(screenValue(budget,{...snapshot,task_usage:{...value,provider_cost_usd:null}}),'UNAVAILABLE');
 assert.equal(currentTaskUsage(value,context,17000),null);
 assert.equal(currentTaskUsage(value,context,999),null);
 for(const change of [{company:'two'},{origin:'other'},{connected:false}])assert.equal(currentTaskUsage(value,{...context,...change},1001),null);
 assert.equal(screenValue(budget,{...snapshot,task_usage:null}),'UNAVAILABLE');
});

import {currentCeoAssignment} from '../web/assets/task-activity.js';
import vm from 'node:vm';
import fs from 'node:fs';

{
const run='190f3065-d78d-4575-a335-fc36822c39ad',other='b53b850b-640f-4fc4-9df9-b3cdf2e23eaf';
const stages=[{actor:'Reader',task:'Read the original inventory'},{actor:'Collector',task:'Capture a public item image'},{actor:'Reviewer',task:'Review and record uncertainty'}];
const state={company_id:'one',jobs:[{run_id:run,intake:{ceo_plan:{assignments:stages}}}]};
const context={company:'one',runId:run,connected:true,active:true};
const event=(agent,kind='call_started',role='worker')=>({run_id:run,company_id:'one',agent,kind,role});
const accepted=index=>({...event(stages[index].actor,'ceo_stage_accepted','coordination'),message:JSON.stringify({accepted:true,actor:stages[index].actor,stage:index,assignment:stages[index]})});
test('actual dispatched stage and accepted handoffs select the approved task, without assuming initial work',()=>{
 assert.equal(currentCeoAssignment(state,[],context),null);
 assert.deepEqual(currentCeoAssignment(state,[event('Reader')],context),{run_id:run,actor:'Reader',task:stages[0].task,stage:0});
 const events=[event('Reader'),accepted(0),accepted(0),event('Collector')];
 const before=JSON.stringify({state,events,context});
 assert.equal(currentCeoAssignment(state,events,context).task,stages[1].task);
 assert.equal(currentCeoAssignment(state,[...events,accepted(1)],context).actor,'Reviewer');
 assert.equal(currentCeoAssignment(state,[...events,accepted(1),accepted(2)],context),null);
 assert.equal(JSON.stringify({state,events,context}),before);
});
test('current native tool/worker identity works with truncated event history, without parsing model output',()=>{
 for(const e of [event('Collector'),event('Collector','tool_started','tool'),event('Collector','tool_result','tool'),event('Collector','frozen_contract_action')]){
  e.message='untrusted or omitted result payload';
  assert.equal(currentCeoAssignment(state,[e],context).task,stages[1].task);
 }
 assert.equal(currentCeoAssignment(state,[event('Reader','call_completed','admin')],context),null);
});
test('foreign, disconnected, stopped, missing or ambiguous state cannot label an assignment current',()=>{
 for(const change of [{connected:false},{active:false},{company:'two'},{runId:other}])assert.equal(currentCeoAssignment(state,[event('Reader')],{...context,...change}),null);
 for(const change of [{company_id:'two'},{run_id:other}])assert.equal(currentCeoAssignment(state,[{...event('Reader'),...change}],context),null);
 for(const kind of ['completed','cancelled','failed','blocked'])assert.equal(currentCeoAssignment(state,[event('Reader'),event('Reader',kind,'harness'),event('Collector')],context),null);
 assert.equal(currentCeoAssignment({...state,jobs:[]},[event('Reader')],context),null);
 for(const jobs of [null,{},true])assert.equal(currentCeoAssignment({...state,jobs},[event('Reader')],context),null);
 assert.equal(currentCeoAssignment({...state,company_id:undefined},[event('Reader')],{...context,company:undefined}),null);
 const duplicate=structuredClone(state);duplicate.jobs[0].intake.ceo_plan.assignments.push(stages[0]);assert.equal(currentCeoAssignment(duplicate,[event('Reader')],context),null);
});
test('a handoff must match the selected frozen stage and actor before advancing display',()=>{
 for(const change of [{accepted:false},{stage:9},{actor:'Other'},{assignment:{actor:'Reader',task:'invented instructions'}}]){
  const e=accepted(0);e.message=JSON.stringify({...JSON.parse(e.message),...change});
  assert.equal(currentCeoAssignment(state,[event('Reader'),e],context),null);
 }
 assert.equal(currentCeoAssignment(state,[event('Reader'),{...accepted(0),message:'not JSON'}],context),null);
});
}

{
const source=fs.readFileSync(new URL('../web/app.js',import.meta.url),'utf8');
const begin=source.indexOf('function gentProfile(id){'),end=source.indexOf('\nfunction updateJobBoard()',begin);
assert.ok(begin>=0&&end>begin);
const runId='190f3065-d78d-4575-a335-fc36822c39ad';
const jobTask='Read the original inventory and preserve its bytes';
function profile(overrides={}){
 const state={config:{agents:[{id:'CTO',specialty:'Configured role: select staffing',planner_model:'Fixture planner',worker_model:'Fixture worker'}]},companyId:'one',runId,working:true,backendOnline:true,
  companyState:{company_id:'one',jobs:[{run_id:runId,intake:{ceo_plan:{assignments:[{actor:'CTO',task:jobTask}]}}}]},events:[{run_id:runId,company_id:'one',kind:'call_started',role:'worker',agent:'CTO'}],
  sameAgent:(a,b)=>a===b,orgRole:()=>null,currentRoute:()=>null,usageFor:()=>({roles:{planner:0,worker:1},calls:1,total:1}),canonicalAgent:id=>id,gentName:id=>id,currentCeoAssignment,...overrides};
 return vm.runInNewContext(source.slice(begin,end)+'\ngentProfile("CTO");',state);
}
test('the real dossier profile uses scoped dispatched stage text instead of configured role duties',()=>{
 const p=profile();assert.equal(p.assignment,jobTask);assert.equal(p.assignmentLabel,'Current assignment');
});
test('stopped, disconnected and non-current profiles label retained duties as responsibilities',()=>{
 for(const overrides of [{working:false},{backendOnline:false},{events:[]}]){
  const p=profile(overrides);assert.equal(p.assignment,'Configured role: select staffing');assert.equal(p.assignmentLabel,'Role responsibilities');
 }
});
test('legacy routed text is preserved with an honest stopped-run label',()=>{
 const p=profile({companyState:null,working:false,currentRoute:()=>({deployments:[{agent_id:'CTO',assignment:'Legacy routed work'}]})});
 assert.equal(p.assignment,'Legacy routed work');assert.equal(p.assignmentLabel,'Previous assignment');
});
}
