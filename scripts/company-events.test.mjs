import test from 'node:test';
import assert from 'node:assert/strict';
import {createServer} from 'node:http';
import {followCompany,projectEvent} from './company-events.mjs';

test('native phase terminal logs expose correlation and timing without caption or source payloads',()=>{
 const secret='private transcript fixture';
 const projected=projectEvent({kind:'native_inference_progress',agent:'Worker',run_id:'run',call_id:'call',model:'local / selected-model',message:JSON.stringify({tool:'audio_transcribe',stage:'inference_started',elapsed_ms:12,source_audit_seq:4,transcript:secret,path:secret,arguments:secret})});
 assert.equal(projected.phase,'inference_started');assert.equal(projected.tool,'audio_transcribe');assert.equal(projected.call_id,'call');assert.equal(projected.elapsed_ms,12);assert.equal(projected.source_audit_seq,4);
 assert.ok(!JSON.stringify(projected).includes(secret));assert.ok(!Object.hasOwn(projected,'result_sha256'));
 const stopped=projectEvent({kind:'native_inference_stopped',message:JSON.stringify({tool:'audio_transcribe',status:'cancelled',error:secret})});
 assert.equal(stopped.phase,'cancelled');assert.ok(!JSON.stringify(stopped).includes(secret));
});

test('terminal projection retains provenance without private prompts, tool data or error bodies',()=>{
 const secret='fixture-private-credential';
 const event={kind:'tool_result',agent:'Engineer Gent',run_id:'run',seq:2,message:JSON.stringify({action:'files:read',ok:true,text:secret}),reply:{text:secret,local_execution:{backend_pid:123,dispatched_at_ms:10,received_at_ms:20,finish_reason:'stop',private:secret}}};
 const projected=projectEvent(event);
 assert.equal(projected.tool,'files:read');assert.equal(projected.ok,true);
 assert.equal(projected.inference.backend_pid,123);assert.equal(projected.result_sha256.length,64);
 assert.ok(!JSON.stringify(projected).includes(secret));
 assert.ok(!JSON.stringify(projectEvent({kind:'ceo_planning_completed',detail:{response:secret,error:secret,model:'local model',status:'failed'}} ,true)).includes(secret));
 const review=projectEvent({kind:'architecture_assessment_checkpoint',detail:{calls:[{agent:'judge',model:'pinned-reviewer',inference:{backend_pid:4,private:secret}}]}},true);
 assert.equal(review.call_snapshots[0].inference.backend_pid,4);assert.ok(!JSON.stringify(review).includes(secret));
});

test('completed CEO audit responses expose native timing without private output',()=>{
 const secret='SIMULATED private CEO output';
 const response={text:secret,local_execution:{backend_pid:123,dispatched_at_ms:10,received_at_ms:20,finish_reason:'stop',cached:false,private:secret}};
 const projected=projectEvent({kind:'ceo_planning_completed',run_id:'planning',detail:{status:'ready',response}},true);
 assert.deepEqual(projected.inference,{backend_pid:123,dispatched_at_ms:10,received_at_ms:20,finish_reason:'stop',cached:false});
 assert.equal(projected.result_sha256.length,64);
 assert.equal(projected.agent,'CEO');assert.equal(projected.task_id,'planning');
 assert.ok(!JSON.stringify(projected).includes(secret));
 const failed=projectEvent({kind:'ceo_planning_completed',detail:{status:'failed',error:secret}},true);
 assert.equal(failed.inference,undefined);assert.equal(failed.result_sha256,undefined);
});

test('CEO understanding phases retain their host call identity without proposal text',()=>{
 const secret='SIMULATED private intake proposal';
 const event=projectEvent({kind:'ceo_understanding_completed',run_id:'planning',detail:{call_id:'a'.repeat(64),status:'understood',response:{text:secret,local_execution:{backend_pid:123,dispatched_at_ms:1,received_at_ms:2}}}},true);
 assert.equal(event.call_id,'a'.repeat(64));assert.equal(event.task_id,'planning');assert.equal(event.agent,'CEO');assert.equal(event.inference.received_at_ms,2);assert.equal(event.result_sha256.length,64);assert.ok(!JSON.stringify(event).includes(secret));
});

test('follower tails new CEO and run events once, then stops without stopping the service',async t=>{
 let fresh=false,initialHistory;
 const seeded=new Promise(resolve=>{initialHistory=resolve;});
 const server=createServer((req,res)=>{
  res.setHeader('content-type','application/json');
  if(req.url==='/api/companies/company'&&req.method==='POST')res.end(JSON.stringify({events:fresh?[{seq:1,run_id:'planning',kind:'ceo_inference_requested',detail:{model:'local'}}]:[]}));
  else if(req.url==='/api/runs'){res.end(JSON.stringify({runs:fresh?[{id:'run',company_id:'company',updated_at_ms:2}]:[]}));initialHistory();}
  else res.end(JSON.stringify({events:[{seq:0,run_id:'run',kind:'call_started',model:'local',agent:'A'},{seq:1,run_id:'run',kind:'completed'}]}));
 });
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));t.after(()=>server.close());
 const controller=new AbortController(),logs=[];
 const running=followCompany({origin:`http://127.0.0.1:${server.address().port}`,company:'company',signal:controller.signal,pollMs:10,write:line=>logs.push(JSON.parse(line))});
 await seeded;fresh=true;
 const deadline=Date.now()+2000;
 while(logs.length<3&&Date.now()<deadline)await new Promise(resolve=>setTimeout(resolve,10));
 controller.abort();await running;
 assert.deepEqual(logs.map(e=>e.event).sort(),['call_started','ceo_inference_requested','completed']);
 assert.ok(server.listening);
});
