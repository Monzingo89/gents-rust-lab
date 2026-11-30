// Presentation of authorized host status only. No routing, tools or inference.
const uuid=value=>typeof value==='string'&&/^[0-9a-f]{8}-[0-9a-f]{4}-[1-8][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i.test(value);
const number=value=>typeof value==='number'&&Number.isFinite(value)&&value>=0?value:null;
const phases={queued:'Queued · waiting for host events',model_request_pending:'Model request pending',model_reply_recorded:'Model reply recorded',read_tool_pending:'Reading authorized evidence',read_tool_returned:'Evidence read returned',validation_pending:'Running authorized checks',validation_returned:'Check result recorded',plan_recorded:'Workflow plan recorded',telemetry_unavailable:'Runtime telemetry unavailable'};
const terminal={generated:'Draft generated · unverified',analyzed:'Analysis recorded',cancelled:'Request cancelled',interrupted:'Execution interrupted',needs_clarification:'Needs clarification',evidence_invalidated:'Evidence invalidated',failed:'Execution failed',timed_out:'Task deadline exceeded',blocked:'Execution blocked',requires_planning:'Planning required',answered:'Source answer recorded',insufficient_evidence:'Insufficient evidence'};

// Native phase observations have no language-model reply/token receipt. Their
// completion describes inference only; tool publication and task QA follow.
export function nativeInferenceActivity(event){
 if(!event||!uuid(event.call_id)||!['native_inference_progress','native_inference_stopped'].includes(event.kind))return null;
 let body;try{body=JSON.parse(event.message);}catch{return null;}
 if(!body||typeof body!=='object'||Array.isArray(body))return null;
 if(body.tool!=='audio_transcribe'||body.task_completion_established!==false)return null;
 if(event.kind==='native_inference_stopped'){
  if(!['cancelled','stopped'].includes(body.status))return null;
  return {active:false,phase:body.status,label:body.status==='cancelled'?'Local transcription cancelled':'Native operation stopped · inspect its receipts'};
 }
 const labels={decode_started:'Decoding the selected media window',model_loading:'Loading the selected local transcription model',inference_started:'Transcribing locally',inference_completed:'Local inference finished · unverified; awaiting the tool result'};
 if(body.call_id!==event.call_id||body.generated_unverified!==true||number(body.elapsed_ms)===null||!Object.hasOwn(labels,body.stage))return null;
 return {active:body.stage!=='inference_completed',phase:body.stage,label:labels[body.stage]};
}

export function runPollDelay(events){
 const native=new Map();
 for(const event of events)if(['native_inference_progress','native_inference_stopped'].includes(event.kind))native.set(event.call_id,event);
 return [...native.values()].some(event=>nativeInferenceActivity(event)?.active)?200:1500;
}

export function taskActivity(result){
 if(!uuid(result?.task_id))return null;
 const status=result.status,progress=result.progress;
 const running=status==='running';
 const phase=running?(progress?.phase||'queued'):status;
 return {task_id:result.task_id,job_id:uuid(progress?.job_id)?progress.job_id:null,status,
  label:running?(phases[phase]||phases.telemetry_unavailable):(terminal[status]||'Execution stopped'),
  phase,active:running,
  model_dispatches:number(progress?.model_dispatches),model_returns:number(progress?.model_returns),
  pending_model_requests:running?number(progress?.pending_model_requests):0,
  generative_model_calls:number(result.measurements?.generative_model_calls),
  input_tokens:number(result.measurements?.input_tokens),output_tokens:number(result.measurements?.output_tokens),
  provider_cost_usd:number(result.measurements?.provider_cost_usd)};
}

export function currentTaskActivity(value,context,now=Date.now()){
 if(!value||!context.connected||value.origin!==context.origin||value.company!==context.company)return null;
 if(now-value.observed_at_ms>15000||now<value.observed_at_ms)return {...value,active:false,stale:true,phase:'stale',label:'Status stale · check task'};
 return value;
}

export function currentTaskUsage(value,context,now=Date.now()){
 if(!value||!context.connected||value.origin!==context.origin||value.company!==context.company)return null;
 if(!Number.isFinite(value.observed_at_ms)||now-value.observed_at_ms>15000||now<value.observed_at_ms)return null;
 return value;
}

export function ceoPlanningActivity(observation,session,context,now=Date.now()){
 if(!uuid(session)||!observation)return null;
 const latest=observation.events?.filter(e=>e.run_id===session&&['ceo_planning_started','ceo_inference_requested','ceo_planning_completed','ceo_planning_abandoned'].includes(e.kind)).sort((a,b)=>a.seq-b.seq).at(-1);
 if(!latest||!['ceo_planning_started','ceo_inference_requested'].includes(latest.kind))return null;
 return currentTaskActivity({...observation,task_id:session,phase:'planning',active:true,label:'CEO planning request pending · local runtime'},context,now);
}

// Read-only current work from the approved ordered plan and scoped host events.
// Assignment metadata never starts inference, changes grants or accepts a task.
export function currentCeoAssignment(companyState,events,context){
 if(context?.connected!==true||context?.active!==true||!uuid(context.runId)||typeof context.company!=='string'||!context.company||companyState?.company_id!==context.company||!Array.isArray(companyState.jobs)||!Array.isArray(events))return null;
 const job=companyState.jobs?.find(job=>job?.run_id===context.runId);
 const stages=job?.intake?.ceo_plan?.assignments;
 if(!Array.isArray(stages)||!stages.length||stages.some(stage=>typeof stage?.actor!=='string'||!stage.actor||typeof stage.task!=='string'||!stage.task.trim())||new Set(stages.map(stage=>stage.actor)).size!==stages.length)return null;
 let current=-1;
 for(const event of events){
  if(event?.run_id!==context.runId||event.company_id!==context.company)continue;
  if(['completed','cancelled','failed','blocked'].includes(event.kind))return null;
  if(event.kind==='ceo_stage_accepted'){
   let body;try{body=JSON.parse(event.message);}catch{return null;}
   const index=body?.stage;
   if(body?.accepted!==true||!Number.isInteger(index)||index<0||index>=stages.length||body.actor!==stages[index].actor||body.assignment?.actor!==stages[index].actor||body.assignment.task!==stages[index].task)return null;
   current=Math.max(current,index+1);
  }else if(event.role==='worker'&&['loading','call_started','call_completed','context_retrieved','frozen_contract_action'].includes(event.kind)||event.role==='tool'&&['tool_started','tool_result'].includes(event.kind)){
   current=Math.max(current,stages.findIndex(stage=>stage.actor===event.agent));
  }
 }
 const stage=stages[current];
 return stage?{run_id:context.runId,actor:stage.actor,task:stage.task,stage:current}:null;
}
