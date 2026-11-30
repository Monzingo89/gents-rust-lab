import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import {spawn,execFileSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
import {createHash} from 'node:crypto';
import {EventEmitter} from 'node:events';
import {fetchPublic} from './browser-public-http.mjs';
import {admittedRequest,projectImageRegions} from './research-browser.mjs';
import {publicBrowserProfile,browserProfile} from '../mcp/src/angular_check/browser_profile.mjs';
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..');

test('image regions clip and scale actual geometry, exclude changed boxes and bound candidates',()=>{
  const sample=(dom_index,box,after=box)=>({dom_index,before:box,after,alt:'untrusted hint',declared_src:null});
  const samples=[
    sample(0,{x:-10.25,y:5.25,width:20,height:10}),
    sample(1,{x:1,y:1,width:20,height:10},{x:2,y:1,width:20,height:10}),
    sample(2,{x:200,y:0,width:20,height:10}),
    sample(3,{x:0,y:0,width:0,height:10}),
    sample(4,{x:NaN,y:0,width:20,height:10}),
  ];
  const result=projectImageRegions(samples,{width:100,height:100},{width:200,height:200});
  assert.equal(result.length,1);
  assert.deepEqual(result[0].box,{left:0,top:10,width:20,height:21});
  assert.equal(result[0].image_index,0);
  const bounded=projectImageRegions(Array.from({length:140},(_,i)=>sample(i,{x:0,y:0,width:10,height:10})),{width:100,height:100},{width:100,height:100});
  assert.equal(bounded.length,24);assert.deepEqual(bounded.map(row=>row.dom_index),Array.from({length:24},(_,i)=>i));
  assert.throws(()=>projectImageRegions([],{width:0,height:100},{width:100,height:100}),/image_geometry_dimensions/);
});

test('public profile removes IP access while preserving the existing offline SDK profile',()=>{
  const old=browserProfile('/fixture/bin/chrome-headless-shell','/fixture/profile',12345);
  const publicProfile=publicBrowserProfile('/fixture/bin/chrome-headless-shell','/fixture/profile');
  assert.match(old,/localhost:12345/);
  assert.doesNotMatch(publicProfile,/remote tcp/);
  assert.match(publicProfile,/deny network-bind \(local ip/);
});
test('anonymous requests keep no credentials and permit only bounded read methods',()=>{
  const fake=(url,method='GET',headers={},body=null)=>({url:()=>url,method:()=>method,headers:()=>headers,postDataBuffer:()=>body});
  const result=admittedRequest(fake('https://example.org/image','GET',{cookie:'secret',authorization:'secret',range:'bytes=100-'}));
  assert.equal(result.headers.range,'bytes=100-2000099');
  assert.equal(result.headers.cookie,undefined);assert.equal(result.headers.authorization,undefined);
  assert.throws(()=>admittedRequest(fake('https://example.org/login','POST')));
  assert.throws(()=>admittedRequest(fake('http://example.org/')));
  assert.doesNotThrow(()=>admittedRequest(fake('https://www.youtube.com/youtubei/v1/player','POST',{},Buffer.from('{}'))));
  assert.throws(()=>admittedRequest(fake('https://www.youtube.com/youtubei/v1/player','POST',{},Buffer.alloc(262145))));
});
test('remaining aggregate allowance constrains the actual HTTP response stream',async()=>{
  const adapters={maxBytes:2,lookup:async()=>[{address:'1.1.1.1',family:4}],request:(_url,_options,callback)=>{
    const request=new EventEmitter();request.destroy=error=>request.emit('error',error);
    request.end=()=>queueMicrotask(()=>{
      const response=new EventEmitter();response.statusCode=200;response.headers={};callback(response);
      response.emit('data',Buffer.from('abc'));response.emit('end');
    });
    return request;
  }};
  await assert.rejects(fetchPublic('https://fixture.invalid/','GET',{},null,adapters),/too large/);
  await assert.rejects(fetchPublic('https://fixture.invalid/','GET',{},null,{maxBytes:0}),/Invalid public response budget/);
});

async function actual(request,media) {
  const folder=fs.mkdtempSync(path.join(os.tmpdir(),'gents-public-browser-test-'));
  const profile=path.join(folder,'profile');fs.mkdirSync(profile,{mode:0o700});
  const child=spawn(process.execPath,[path.join(root,'scripts/fixtures/research-browser-driver.mjs')],{cwd:root,detached:true,env:{PATH:'/usr/bin:/bin'},stdio:['pipe','pipe','pipe']});
  const output=[];const errors=[];let bytes=0;
  child.stdout.on('data',chunk=>{bytes+=chunk.length;if(bytes>18*1024*1024)process.kill(-child.pid,'SIGKILL');else output.push(chunk);});
  child.stderr.on('data',chunk=>{if(Buffer.concat(errors).length<8192)errors.push(chunk);});
  child.stdin.end(JSON.stringify({root,profile,request,media}));
  const timer=setTimeout(()=>{try{process.kill(-child.pid,'SIGKILL');}catch{}},60000);
  try {
    const code=await new Promise((resolve,reject)=>{child.on('error',reject);child.on('close',resolve);});
    assert.equal(code,0,Buffer.concat(errors).toString());
    const response=JSON.parse(Buffer.concat(output).toString());
    assert.equal(response.ok,true,JSON.stringify({...response,stderr:Buffer.concat(errors).toString()}));
    return response.result;
  } finally {
    clearTimeout(timer);try{process.kill(-child.pid,'SIGKILL');}catch{}
    fs.rmSync(folder,{recursive:true,force:true});
  }
}
test('real confined browser loads actual image pixels and captures a page',{skip:process.platform!=='darwin'},async()=>{
  const result=await actual({op:'page',url:'https://capture-fixture.invalid/'});
  assert.equal(result.images.loaded,1);assert.equal(result.title,'Actual browser fixture');
  assert.equal(result.outer_network_denied,true);assert.equal(result.identity_verified,false);
  assert.equal(result.schema_version,2);assert.match(result.captured_at,/^\d{4}-\d\d-\d\dT/);
  assert.match(result.documents[0].received_at,/^\d{4}-\d\d-\d\dT/);
  assert.ok(Buffer.from(result.png_hex,'hex').subarray(0,8).equals(Buffer.from('89504e470d0a1a0a','hex')));
});
test('native image regions use browser geometry despite hostile page methods',{skip:process.platform!=='darwin'},async()=>{
  const result=await actual({op:'page',url:'https://capture-fixture.invalid/geometry'});
  assert.equal(result.image_geometry.version,1);
  assert.equal(result.image_geometry.coordinate_space,'screenshot_pixels');
  assert.equal(result.image_geometry.observations,'bracketed_not_atomic');
  assert.equal(result.image_geometry.occlusion_checked,false);
  assert.equal(result.image_geometry.width,1440);assert.equal(result.image_geometry.height,1000);
  assert.deepEqual(result.image_candidates.map(row=>row.box),[
    {left:120,top:80,width:320,height:240},
    {left:0,top:400,width:90,height:80},
  ]);
  assert.equal(result.image_candidates[0].image_index,0);
  assert.equal(result.image_candidates[0].alt,'main fixture');
  assert.equal(result.image_candidates[0].declared_src,'https://capture-fixture.invalid/object.svg');
  assert.ok(result.image_candidates.every(row=>row.bounds_bracketed===true));
});
test('real browser discovers source captions without playing or inventing text',{skip:process.platform!=='darwin'},async()=>{
  const result=await actual({op:'captions',url:'https://capture-fixture.invalid/',language:'en'});
  assert.equal(result.kind,'captions');assert.equal(result.language,'en');
  const bytes=Buffer.from(result.artifact_hex,'hex');assert.match(bytes.toString(),/00:01.000 --> 00:03.000/);
  assert.equal(result.raw_source_sha256,createHash('sha256').update(bytes).digest('hex'));
  assert.equal(result.source_text_accuracy_verified,false);
  const direct=await actual({op:'captions',url:'https://capture-fixture.invalid/captions.vtt',direct:true});
  assert.equal(direct.discovery,'direct_url');assert.equal(direct.language,null);
  assert.equal(direct.documents[0].body_sha256,direct.raw_source_sha256);
  assert.equal(direct.artifact_hex,result.artifact_hex);
});
test('real playback seeks and pauses on a different decoded video frame',{skip:process.platform!=='darwin'},async()=>{
  const folder=fs.mkdtempSync(path.join(os.tmpdir(),'gents-video-fixture-'));const media=path.join(folder,'clip.mp4');
  try {
    execFileSync('ffmpeg',['-loglevel','error','-f','lavfi','-i','color=c=red:s=320x240:r=5:d=1','-f','lavfi','-i','color=c=blue:s=320x240:r=5:d=1','-filter_complex','[0:v][1:v]concat=n=2:v=1:a=0[v]','-map','[v]','-c:v','libx264','-pix_fmt','yuv420p','-movflags','+faststart',media],{timeout:15000});
    const result=await actual({op:'video',url:'https://capture-fixture.invalid/',seek_ms:1400,play_ms:100},media);
    assert.equal(result.video.paused,true);assert.ok(Math.abs(result.video.observed_time_ms-1400)<300);
    const png=path.join(folder,'frame.png');fs.writeFileSync(png,Buffer.from(result.png_hex,'hex'));
    const pixel=JSON.parse(execFileSync(path.join(root,'.venv-inference/bin/python'),['-c','import json,sys;from PIL import Image;im=Image.open(sys.argv[1]).convert("RGB");print(json.dumps(im.getpixel((im.width//2,im.height//3))))',png],{encoding:'utf8',timeout:10000}));
    assert.ok(pixel[2]>200 && pixel[0]<40,`expected blue decoded frame, received ${pixel}`);
    const downloaded=await actual({op:'download',url:'https://capture-fixture.invalid/',format:'mp4',max_bytes:8*1024*1024},media);
    assert.equal(downloaded.kind,'media_download');assert.equal(downloaded.complete_response,true);
    assert.ok(Buffer.from(downloaded.artifact_hex,'hex').equals(fs.readFileSync(media)));
    const direct=await actual({op:'download',url:'https://capture-fixture.invalid/clip.mp4',direct:true,format:'mp4',max_bytes:8*1024*1024},media);
    assert.equal(direct.discovery,'direct_url');assert.ok(Buffer.from(direct.artifact_hex,'hex').equals(fs.readFileSync(media)));
  } finally {fs.rmSync(folder,{recursive:true,force:true});}
});
