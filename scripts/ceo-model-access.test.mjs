import test from 'node:test';
import assert from 'node:assert/strict';
import {prepareModelAccess} from '../web/assets/ceo-model-access.js';
import {sameApprovalContext} from '../web/assets/owner-authorization.js';
const stages=[{tools:['image_review','audio_transcribe']}];
const catalog={vision:{profile_sha256:'a'.repeat(64),isolation_supported:true,profiles:[{model_id:'vision-one',installed:true},{model_id:'vision-two',installed:true}]},transcription:{profile_sha256:'b'.repeat(64),profiles:[{model_id:'speech-one',checkpoint_present:true,runtime_present:true,isolation_supported:true}]}};
const selection={max_model_calls:'8',allowed_vision_models:['vision-two'],allowed_transcription_models:['speech-one']};
test('owner subset and finite limit survive without choosing a default model',()=>{
 assert.deepEqual(prepareModelAccess(selection,stages,catalog),{max_model_calls:8,allowed_vision_models:['vision-two'],vision_profile_sha256:'a'.repeat(64),allowed_transcription_models:['speech-one'],transcription_profile_sha256:'b'.repeat(64)});
 assert.deepEqual(prepareModelAccess({max_model_calls:4},[{tools:['files:read']}],null),{max_model_calls:4});
});
test('missing, duplicate, unknown, unavailable and excessive choices are rejected',()=>{
 for(const patch of [{max_model_calls:true},{max_model_calls:null},{max_model_calls:''},{max_model_calls:0},{max_model_calls:1025},{max_model_calls:1.5},{allowed_vision_models:[]},{allowed_vision_models:['unknown']},{allowed_vision_models:['vision-one','vision-one']}])assert.throws(()=>prepareModelAccess({...selection,...patch},stages,catalog));
 const absent=structuredClone(catalog);absent.transcription.profiles[0].runtime_present=false;
 assert.throws(()=>prepareModelAccess(selection,stages,absent));
 assert.throws(()=>prepareModelAccess(selection,[{tools:['image_review']}],catalog));
});
test('changing model choices or call limit invalidates the exact approval context',()=>{
 const context={base:'http://127.0.0.1:8788',companyId:'fixture',session:'planning',revision:1,bindingsText:'[]',authorizationMode:'model_review',modelAccessSelection:JSON.stringify(selection)};
 assert.equal(sameApprovalContext(context,{...context}),true);
 assert.equal(sameApprovalContext(context,{...context,modelAccessSelection:JSON.stringify({...selection,max_model_calls:9})}),false);
 assert.equal(sameApprovalContext(context,{...context,modelAccessSelection:JSON.stringify({...selection,allowed_vision_models:['vision-one']})}),false);
});
