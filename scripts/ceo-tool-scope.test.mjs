import test from 'node:test';
import assert from 'node:assert/strict';
import {planningConstraints} from '../web/assets/ceo-tool-scope.js';
const catalog=['item_batch','item_batch:claim','item_batch:record','public_capture:page','files:read'];
test('owner chooses a ceiling without prescribing actors, models or a workflow',()=>{
 assert.equal(planningConstraints(null,{},catalog),undefined);
 assert.deepEqual(planningConstraints(null,{separate:true},catalog),{separate_source_writers:true});
 assert.deepEqual(planningConstraints(null,{limited:true,tools:['item_batch:claim','item_batch:record']},catalog),{tool_ceiling:['item_batch:claim','item_batch:record']});
 assert.deepEqual(planningConstraints(null,{limited:true,tools:['item_batch'],separate:true},catalog),{tool_ceiling:['item_batch'],separate_source_writers:true});
});
test('an explicit empty ceiling remains empty rather than turning into unrestricted tools',()=>{
 assert.deepEqual(planningConstraints(null,{limited:true,tools:[]},catalog),{tool_ceiling:[]});
});
test('saved constraints survive followup and cannot be broadened by changed controls',()=>{
 const retained={tool_ceiling:['files:read'],separate_source_writers:false};
 const result=planningConstraints(retained,{limited:false,separate:true,tools:['item_batch']},catalog);
 assert.deepEqual(result,retained);assert.notEqual(result,retained);
 result.tool_ceiling.push('item_batch');assert.deepEqual(retained.tool_ceiling,['files:read']);
});
test('unknown, duplicate, nontext and excessive selections are rejected',()=>{
 for(const tools of [null,'files:read',['unknown'],['files:read','files:read'],[true],Array(129).fill('files:read')])assert.throws(()=>planningConstraints(null,{limited:true,tools},catalog));
 assert.throws(()=>planningConstraints(null,{limited:true,tools:['files:read']},undefined));
});
