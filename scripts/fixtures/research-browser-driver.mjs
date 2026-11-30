// Synthetic HTTP resources for real browser integration tests; not public
// evidence and never imported by the production controller's CLI.
import fs from 'node:fs';
import {capture} from '../research-browser.mjs';
const config=JSON.parse(fs.readFileSync(0,'utf8'));
const transport=async (url,method,headers) => {
  const target=new URL(url);
  if(target.origin!=='https://capture-fixture.invalid') throw Error('fixture_origin_only');
  const html='<html><head><title>Actual browser fixture</title></head><body><h1>Public capture fixture</h1><img src="/object.svg" width="320" height="240"><a href="/next">Next item</a><video width="320" height="240" controls src="/clip.mp4"><track kind="captions" src="/captions.vtt" srclang="en"></video></body></html>';
  let body,type;
  if(target.pathname==='/'){body=Buffer.from(html);type='text/html';}
  else if(target.pathname==='/geometry'){
    body=Buffer.from(`<html><body style="margin:0"><img alt="main fixture" src="/object.svg" style="position:absolute;left:120px;top:80px;width:320px;height:240px"><img alt="clipped fixture" src="/object.svg" style="position:absolute;left:-10px;top:400px;width:100px;height:80px"><img alt="hidden fixture" src="/object.svg" style="display:none"><img alt="offscreen fixture" src="/object.svg" style="position:absolute;left:0;top:1200px;width:200px;height:100px"><script>Element.prototype.getBoundingClientRect=()=>({x:9000,y:9000,width:1,height:1});</script></body></html>`);type='text/html';
  }
  else if(target.pathname==='/object.svg'){body=Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" width="320" height="240"><rect width="320" height="240" fill="red"/><text x="20" y="120" fill="white">Item 00001</text></svg>');type='image/svg+xml';}
  else if(target.pathname==='/clip.mp4' && config.media){body=fs.readFileSync(config.media);type='video/mp4';}
  else if(target.pathname==='/captions.vtt'){body=Buffer.from('WEBVTT\n\n00:01.000 --> 00:03.000\nItem 00042 blue finish\n');type='text/vtt';}
  else return {status:404,headers:{'content-type':'text/plain'},body:Buffer.from('missing fixture')};
  if(headers.range){
    const [start,last]=headers.range.slice(6).split('-').map(Number);const end=Math.min(last,body.length-1);
    return {status:206,headers:{'content-type':type,'accept-ranges':'bytes','content-range':`bytes ${start}-${end}/${body.length}`},body:body.subarray(start,end+1)};
  }
  return {status:200,headers:{'content-type':type,'accept-ranges':'bytes'},body};
};
try {
  const result=await capture(config.request,config,transport);
  if(result.artifact_bytes){result.artifact_hex=result.artifact_bytes.toString('hex');delete result.artifact_bytes;}
  process.stdout.write(JSON.stringify({ok:true,result}));
}
catch(error){process.stdout.write(JSON.stringify({ok:false,stage:error.captureStage,message:error.message}));}
