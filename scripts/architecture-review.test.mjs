import test from 'node:test';
import assert from 'node:assert/strict';
import {reviewController,architectureRepairRequest,architectureContinuationRequest} from '../web/assets/architecture-review.js';
test('lost native review response is inspected by GET and never reissued',async()=>{
 const calls=[];const controller=reviewController({uuid:()=> 'fixed',request:async(path,options)=>{calls.push(options?.method||'GET');if(options)throw Error('lost reply');return {status:'ready_for_owner_review'};}});
 const context={company:'fixture',planning:'planning',revision:2,speed:'fast',days:14};
 await assert.rejects(controller.start(context));await assert.rejects(controller.start(context));
 assert.equal((await controller.inspect()).status,'ready_for_owner_review');assert.deepEqual(calls,['POST','GET']);
});
test('output routing and unknown review states cannot enable another POST',async()=>{
 for(const state of ['pending_output_judge','pending_judge','future_unknown_state']){
  const calls=[];const controller=reviewController({uuid:()=> 'fixed',request:async(_path,options)=>{calls.push(options?.method||'GET');return {status:state};}});
  const input={company:'fixture',planning:'planning',revision:2,speed:'patient',days:1};
  await controller.start(input);await assert.rejects(controller.start(input));await controller.inspect();await assert.rejects(controller.start(input));assert.deepEqual(calls,['POST','GET']);
 }
});

test('an explicit architecture repair preserves requirements and binds the current planning revision',()=>{
 const context={company:'owner/company',session:'planning',revision:3};
 const review={id:'review',planning_id:'planning',request:{expected_revision:3},status:'staffing_review_required',recommendation:{},review:{},execution_authorized:false,task_accepted:false};
 const request=architectureRepairRequest(review,context);
 assert.equal(request.path,'/api/companies/owner%2Fcompany/planning/planning');
 assert.equal(request.body.expected_revision,3);assert.equal(request.body.message_kind,'planning_repair');
 assert.deepEqual(Object.keys(request.body).sort(),['expected_revision','message','message_kind']);
 assert.throws(()=>architectureRepairRequest(review,{...context,revision:4}));
 assert.throws(()=>architectureRepairRequest(review,{...context,session:'another'}));
 for(const status of ['ready_for_owner_review','pending_judge','failed','future_state'])assert.throws(()=>architectureRepairRequest({...review,status},context));
 assert.throws(()=>architectureRepairRequest({...review,execution_authorized:true},context));
 assert.throws(()=>architectureRepairRequest({...review,task_accepted:true},context));
 assert.throws(()=>architectureRepairRequest({...review,review:null},context));
});

test('incomplete criterion coverage uses the existing explicit repair without replacing owner requirements',()=>{
 const context={company:'fixture',session:'planning',revision:2};
 const review={planning_id:'planning',request:{expected_revision:2},status:'review_required',recommendation:{architecture:'ordered',agent_count:1},review:{verdict:'accept',coverage:[{criterion:0,stages:[],status:'missing'}]},plan_review:{coverage_required:true,coverage_complete:false},execution_authorized:false,task_accepted:false};
 const request=architectureRepairRequest(review,context);
 assert.equal(request.body.message_kind,'planning_repair');assert.equal(request.body.expected_revision,2);
 assert.deepEqual(Object.keys(request.body).sort(),['expected_revision','message','message_kind']);
 assert.match(request.body.message,/Preserve every original acceptance criterion/);
 assert.equal(request.body.message.includes('"criterion"'),false);
});


test('a continuation requests the retained server review without supplying prompts or model choices',()=>{
 const scope={company:'owner/company',session:'planning',revision:3};
 const review={id:'retained-assessment',planning_id:'planning',request:{expected_revision:3},status:'review_required',recommendation:{},review:{},execution_authorized:false,task_accepted:false};
 const request=architectureContinuationRequest(review,scope);
 assert.equal(request.path,'/api/companies/owner%2Fcompany/planning/planning');
 assert.deepEqual(request.body,{op:'continue',expected_revision:3,assessment_id:'retained-assessment'});
 assert.throws(()=>architectureContinuationRequest({...review,id:null},scope));
 assert.throws(()=>architectureContinuationRequest({...review,execution_authorized:true},scope));
 assert.throws(()=>architectureContinuationRequest({...review,task_accepted:true},scope));
 assert.throws(()=>architectureContinuationRequest({...review,status:'ready_for_owner_review'},scope));
 assert.throws(()=>architectureContinuationRequest(review,{...scope,revision:4}));
 assert.throws(()=>architectureContinuationRequest(review,{...scope,session:'another'}));
});
