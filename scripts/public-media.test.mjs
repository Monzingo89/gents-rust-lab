import test from 'node:test';
import assert from 'node:assert/strict';
import {getPublic,wholeMedia} from './public-media.mjs';

test('public media follows bounded HTTPS redirects without credentials',async()=>{
  const urls=[];
  const result=await getPublic('https://fixture.invalid/start',async input=>{
    urls.push(input.url);assert.equal(input.headers.cookie,undefined);
    return urls.length===1?{status:302,headers:{location:'/actual'},body:Buffer.alloc(0)}:{status:200,headers:{},body:Buffer.from('source')};
  });
  assert.equal(result.url,'https://fixture.invalid/actual');assert.equal(result.body.toString(),'source');
  await assert.rejects(getPublic('https://fixture.invalid/',async()=>({status:302,headers:{location:'file:///private/sentinel'}})));
  await assert.rejects(getPublic('https://fixture.invalid/',async()=>({status:302,headers:{location:'https://user:secret@fixture.invalid/'}})));
  await assert.rejects(getPublic('https://fixture.invalid/',async()=>({status:302,headers:{location:'/'}})),/redirect_limit/);
});
test('complete ranged downloads bind every byte and representation identity',async()=>{
  const data=Buffer.alloc(4*1024*1024+7,91);
  const reader=async input=>{
    const [start,last]=input.headers.range.slice(6).split('-').map(Number);const end=Math.min(last,data.length-1);
    if(start)assert.equal(input.headers['if-range'],'"frozen"');
    return {status:206,headers:{etag:'"frozen"','content-range':`bytes ${start}-${end}/${data.length}`},body:data.subarray(start,end+1)};
  };
  const result=await wholeMedia('https://fixture.invalid/video',8*1024*1024,reader);
  assert.ok(result.body.equals(data));assert.equal(result.range_validator,'etag');
  await assert.rejects(wholeMedia('https://fixture.invalid/video',1024,reader),/size_or_range/);
  await assert.rejects(wholeMedia('https://fixture.invalid/video',8*1024*1024,async input=>{
    const result=await reader(input);if(input.headers['if-range'])result.headers.etag='"changed"';return result;
  }),/changed_during_download/);
  await assert.rejects(wholeMedia('https://fixture.invalid/video',8*1024*1024,async input=>{
    const result=await reader(input);delete result.headers.etag;return result;
  }),/range_identity_unavailable/);
});
test('an ignored range can only yield an entire bounded first response',async()=>{
  const result=await wholeMedia('https://fixture.invalid/video',64,async()=>({status:200,headers:{},body:Buffer.from('complete')}));
  assert.equal(result.body.toString(),'complete');assert.equal(result.range_validator,'single_complete_response');
  await assert.rejects(wholeMedia('https://fixture.invalid/video',2,async()=>({status:200,headers:{},body:Buffer.from('oversized')})),/size_limit/);
  await assert.rejects(wholeMedia('https://fixture.invalid/video',64,async()=>({status:403,headers:{},body:Buffer.from('denied')})),error=>error.publicCode==='public_media_http_unavailable'&&error.httpStatus===403);
});
