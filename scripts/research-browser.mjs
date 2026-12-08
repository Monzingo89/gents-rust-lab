// Host controller only. Untrusted page JS runs in a separate network-denied
// browser. Model input never supplies code, runtime flags, credentials or paths.
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import {createHash} from 'node:crypto';
import childProcess from 'node:child_process';
import {syncBuiltinESMExports} from 'node:module';
import {pathToFileURL} from 'node:url';
import {fetchPublic} from './browser-public-http.mjs';
import {acquireMedia} from './public-media.mjs';
import {publicUrl} from './public-network.mjs';
import {publicBrowserProfile} from '../mcp/src/angular_check/browser_profile.mjs';

const pgid = pid => Number(childProcess.execFileSync('/bin/ps', ['-p', String(pid), '-o', 'pgid='], {encoding:'utf8'}).trim());
const MAX_REQUESTS = 200;
const MAX_BYTES = 64 * 1024 * 1024;
const IMAGE_SCAN_LIMIT = 128;
const IMAGE_CANDIDATE_LIMIT = 24;

// Geometry is a crop lead, not evidence of visibility, occlusion or identity.
// Keep only the same native element box observed on both sides of the capture.
export function projectImageRegions(samples, viewport, pixels) {
  if (![viewport.width,viewport.height,pixels.width,pixels.height].every(value=>Number.isFinite(value)&&value>0)
      || ![pixels.width,pixels.height].every(value=>Number.isInteger(value)&&value<=4096)) throw Error('image_geometry_dimensions');
  const scaleX=pixels.width/viewport.width,scaleY=pixels.height/viewport.height;
  return samples.slice(0,IMAGE_SCAN_LIMIT).flatMap(sample=>{
    const {before,after}=sample;
    if(!before||!after||!Number.isInteger(sample.dom_index)||sample.dom_index<0||sample.dom_index>=IMAGE_SCAN_LIMIT
      || !['x','y','width','height'].every(key=>Number.isFinite(before[key])&&before[key]===after[key])
      || before.width<=0||before.height<=0)return [];
    const left=Math.max(0,Math.min(pixels.width,Math.floor(before.x*scaleX)));
    const top=Math.max(0,Math.min(pixels.height,Math.floor(before.y*scaleY)));
    const right=Math.max(0,Math.min(pixels.width,Math.ceil((before.x+before.width)*scaleX)));
    const bottom=Math.max(0,Math.min(pixels.height,Math.ceil((before.y+before.height)*scaleY)));
    if(right<=left||bottom<=top)return [];
    return [{dom_index:sample.dom_index,box:{left,top,width:right-left,height:bottom-top},
      alt:sample.alt,declared_src:sample.declared_src,bounds_bracketed:true}];
  }).sort((a,b)=>b.box.width*b.box.height-a.box.width*a.box.height||a.dom_index-b.dom_index)
    .slice(0,IMAGE_CANDIDATE_LIMIT).map((row,image_index)=>({image_index,...row}));
}

async function imageObservations(page) {
  const images=page.locator('img'),observations=[];
  const count=Math.min(await images.count(),IMAGE_SCAN_LIMIT),started=Date.now();
  for(let dom_index=0;dom_index<count&&Date.now()-started<5000;dom_index++){
    let element;
    try {
      element=await images.nth(dom_index).elementHandle({timeout:100});
      if(!element)continue;
      // Chromium implements this through DOM.getBoxModel, not page-defined JS.
      const before=await element.boundingBox();
      if(!before||before.width<=0||before.height<=0){await element.dispose();continue;}
      const alt=(await element.getAttribute('alt')||'').slice(0,160);
      let declared_src=null;
      try {
        const src=await element.getAttribute('src');
        if(src&&src.length<=1024){const url=publicUrl(new URL(src,page.url()).href).href;if(url.length<=512)declared_src=url;}
      }catch{}
      observations.push({element,dom_index,before,alt,declared_src});
    } catch {if(element)await element.dispose().catch(()=>{});}
  }
  return observations;
}

export function admittedRequest(request) {
  const target = publicUrl(request.url());
  const method = request.method();
  const videoRead = method === 'POST' && ['www.youtube.com', 'www.youtube-nocookie.com', 'm.youtube.com'].includes(target.hostname)
    && /^\/youtubei\/v1\/(player|next|browse|get_transcript)$/.test(target.pathname);
  if (!['GET','HEAD'].includes(method) && !videoRead) throw Error('read_only_browser_request');
  const body = request.postDataBuffer();
  if (body && body.length > 256 * 1024) throw Error('browser_request_body_budget');
  const headers = {'accept-encoding':'identity', 'accept':request.headers().accept || '*/*', 'user-agent':request.headers()['user-agent'] || 'Mozilla/5.0'};
  if(videoRead) headers['content-type']='application/json';
  // Never forward cookies, bearer tokens, referer headers or browser
  // storage. Media is requested in bounded byte ranges rather than whole files.
  const range = request.headers().range;
  if (range && /^bytes=\d+-\d*$/.test(range)) {
    const [start,end] = range.slice(6).split('-').map(value => value === '' ? null : Number(value));
    if (!Number.isSafeInteger(start) || (end !== null && (!Number.isSafeInteger(end) || end < start))) throw Error('invalid_media_range');
    headers.range = `bytes=${start}-${Math.min(end ?? start + 2_000_000 - 1, start + 2_000_000 - 1)}`;
  }
  return {url:target.href,method,headers,body};
}

async function driver(host) {
  return await import(pathToFileURL(path.join(host.root, 'node_modules/playwright-core/index.mjs')).href);
}
function runtimeBrowser(host) {
  if (host.browser) {
    const browser=fs.realpathSync(host.browser);
    if (path.basename(browser)!=='chrome-headless-shell') throw Error('installed_headless_shell_required');
    return browser;
  }
  const registry=JSON.parse(fs.readFileSync(path.join(host.root,'node_modules/playwright-core/browsers.json'),'utf8'));
  const revision=registry.browsers.find(browser=>browser.name==='chromium-headless-shell')?.revision;
  if (!/^\d+$/.test(revision || '')) throw Error('installed_browser_registry_missing');
  const platform=process.arch==='arm64'?'mac-arm64':'mac';
  for (const cache of ['gents-sdk/browsers','ms-playwright']) {
    const file=path.join(os.homedir(),'Library/Caches',cache,`chromium_headless_shell-${revision}`,`chrome-headless-shell-${platform}`,'chrome-headless-shell');
    if(fs.existsSync(file))return fs.realpathSync(file);
  }
  throw Error('installed_headless_shell_missing_no_download');
}
export async function capture(request, host, transport = fetchPublic) {
  if (process.platform !== 'darwin' || pgid(process.pid) !== process.pid) throw Error('owned_macos_process_group_required');
  publicUrl(request.url);
  const nativeSpawn = childProcess.spawn;
  let browserPid;
  childProcess.spawn = (command,args,options) => {
    const child = nativeSpawn(command,args,{...options,detached:false});
    if (command === '/usr/bin/sandbox-exec') browserPid = child.pid;
    return child;
  };
  syncBuiltinESMExports();
  let browser;
  let closing = false;
  let network = Promise.resolve();
  const statistics = {requests:0,received_bytes:0,blocked_requests:0};
  const documents=[];
  let stage = 'launch';
  try {
    const {chromium} = await driver(host);
    const executable = runtimeBrowser(host);
    const profile = fs.realpathSync(host.profile);
    const policy = publicBrowserProfile(executable,profile);
    browser = await chromium.launch({
      executablePath:'/usr/bin/sandbox-exec',ignoreDefaultArgs:true,
      args:['-p',policy,executable,'--no-sandbox','--headless','--remote-debugging-pipe','--no-first-run','--no-default-browser-check','--disable-background-networking','--disable-breakpad','--disable-component-update','--disable-sync','--disable-extensions','--disable-gpu','--renderer-process-limit=2','--autoplay-policy=no-user-gesture-required',`--user-data-dir=${profile}`],
      env:{PATH:'/usr/bin:/bin',LC_ALL:'C',TMPDIR:profile},timeout:15000,
    });
    if (pgid(browserPid) !== process.pid) throw Error('browser_process_group_mismatch');
    const context = await browser.newContext({serviceWorkers:'block',permissions:[],acceptDownloads:false,viewport:{width:1440,height:1000}});
    await context.routeWebSocket('**/*',socket => socket.close());
    const read = async input => {
        if (++statistics.requests > MAX_REQUESTS || statistics.received_bytes >= MAX_BYTES) throw Error('browser_network_budget');
        // Serialize transport reads so concurrent page resources cannot each
        // spend the same remaining byte allowance.
        const previous = network;
        let release;
        network = new Promise(resolve => {release=resolve;});
        await previous;
        let response;
        try {
          const maxBytes = Math.min(8_000_000, MAX_BYTES-statistics.received_bytes);
          if(closing || maxBytes<1)throw Error('browser_network_budget');
          response = await transport(input.url,input.method,input.headers,input.body,{maxBytes});
          if(!Buffer.isBuffer(response.body) || response.body.length>maxBytes)throw Error('browser_response_budget');
          statistics.received_bytes += response.body.length;
        } finally {release();}
        return response;
    };
    await context.route('**/*',async route => {
      try {
        if(['captions','download'].includes(request.op) && ['image','media','font'].includes(route.request().resourceType())) {
          statistics.blocked_requests++;await route.abort();return;
        }
        const input = admittedRequest(route.request());
        const response = await read(input);
        const headers = {...response.headers};
        delete headers['set-cookie'];
        if(route.request().isNavigationRequest() && !route.request().frame().parentFrame()) {
          if(documents.length>=32)throw Error('navigation_budget');
          documents.push({url:input.url,status:response.status,body_sha256:createHash('sha256').update(response.body).digest('hex'),received_at:new Date().toISOString()});
        }
        await route.fulfill({...response,headers});
      } catch {
        statistics.blocked_requests++;
        await route.abort().catch(() => {});
      }
    });
    const page = await context.newPage();
    page.setDefaultTimeout(10000);
    stage = 'navigation';
    const response = request.direct?null:await page.goto(request.url,{waitUntil:'domcontentloaded',timeout:45000});
    if (!request.direct && !response) throw Error('public_page_unavailable');
    for (const action of request.actions || []) {
      stage = 'click';
      await page.locator(`css=${action.selector}`).first().click({timeout:5000});
    }
    stage = 'resources';
    await page.waitForTimeout(1500);
    let video = null;
    let target = page;
    if (request.op === 'video') {
      stage = 'video';
      const media = page.locator('video').nth(request.video_index || 0);
      await media.waitFor({state:'visible',timeout:10000});
      await media.evaluate(async element => {
        element.muted = true;
        await element.play();
      });
      await page.waitForTimeout(Math.min(request.play_ms ?? 200,2000));
      await media.evaluate((element,seconds) => {element.pause();element.currentTime=seconds;},request.seek_ms / 1000);
      await page.waitForFunction(({index,time}) => {
        const element=document.querySelectorAll('video')[index];
        return element && element.readyState>=2 && element.videoWidth>0 && !element.seeking && Math.abs(element.currentTime-time)<0.3;
      },{index:request.video_index || 0,time:request.seek_ms/1000},{timeout:15000});
      await media.evaluate(element=>element.pause());
      video = await media.evaluate(element => ({observed_time_ms:Math.round(element.currentTime*1000),duration_ms:Number.isFinite(element.duration)?Math.round(element.duration*1000):null,paused:element.paused,width:element.videoWidth,height:element.videoHeight}));
      const box=await media.boundingBox();
      if(!video.paused || !box || box.width<1 || box.height<1 || box.width>4096 || box.height>4096)throw Error('video_frame_bounds');
      target = media;
    }
    stage = ['captions','download'].includes(request.op)?request.op:'screenshot';
    let payload;
    if(['captions','download'].includes(request.op)) {
      payload = await acquireMedia(page,request,read);
    } else {
      const observations=request.op==='page'?await imageObservations(page):[];
      const png = await target.screenshot({type:'png',timeout:10000});
      if (png.length > 8 * 1024 * 1024) throw Error('screenshot_byte_budget');
      payload = {kind:request.op === 'video' ? 'video_frame' : 'page_screenshot',png_hex:png.toString('hex')};
      if(request.op==='page'){
        for(const sample of observations){
          try {sample.after=await sample.element.boundingBox();}catch{sample.after=null;}
          await sample.element.dispose().catch(()=>{});
        }
        const pixels={width:png.readUInt32BE(16),height:png.readUInt32BE(20)},viewport=page.viewportSize();
        payload.image_candidates=projectImageRegions(observations,viewport,pixels);
        payload.image_geometry={version:1,coordinate_space:'screenshot_pixels',...pixels,
          viewport_width:viewport.width,viewport_height:viewport.height,method:'browser_box_model',
          observations:'bracketed_not_atomic',occlusion_checked:false,identity_verified:false,
          scan_limit:IMAGE_SCAN_LIMIT,candidate_limit:IMAGE_CANDIDATE_LIMIT};
      }
    }
    if(request.direct)documents.push(...payload.source_responses);
    delete payload.source_responses;
    const displayedUrl = request.direct?publicUrl(documents.at(-1)?.url || '').href:publicUrl(page.url()).href;
    const url = publicUrl(documents.at(-1)?.url || '').href;
    const result = {
      schema_version:2,requested_url:request.url,url,displayed_url:displayedUrl,
      captured_at:new Date().toISOString(),title:(await page.title()).slice(0,300),
      text:(await page.locator('body').innerText()).slice(0,8000),
      links:await page.locator('a[href]').evaluateAll(nodes=>nodes.slice(0,30).map(node=>({text:(node.textContent || '').slice(0,100),url:node.href.slice(0,1024)}))),
      images:await page.locator('img').evaluateAll(nodes=>({total:nodes.length,loaded:nodes.filter(node=>node.complete && node.naturalWidth>0).length})),
      documents,page_status:documents.at(-1)?.status ?? response?.status(),access_status:(documents.at(-1)?.status ?? response?.status())>=400?'http_unavailable':'page_loaded',
      video,statistics,...payload,
      browser_version:browser.version(),outer_network_denied:true,anonymous:true,untrusted_content:true,identity_verified:false,
      discovery:request.direct?'direct_url':'page_metadata',
    };
    return result;
  } catch (error) {
    error.captureStage = stage;
    throw error;
  } finally {
    closing = true;
    if (browser) await browser.close().catch(()=>{});
    childProcess.spawn = nativeSpawn;
    syncBuiltinESMExports();
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  try {
    const config = JSON.parse(fs.readFileSync(0,'utf8'));
    if (process.argv[2] === '--runtime') {
      const browser=runtimeBrowser(config);
      process.stdout.write(JSON.stringify({browser,node:process.execPath}));
    } else {
      const result=await capture(config.request,config);
      if(config.artifact) {
        const bytes=result.artifact_bytes || Buffer.from(result.png_hex || '', 'hex');
        if(!Buffer.isBuffer(bytes)||bytes.length<1||bytes.length>64*1024*1024)throw Error('artifact_budget');
        fs.writeFileSync(config.artifact,bytes,{flag:'wx',mode:0o600});
        delete result.artifact_bytes;delete result.png_hex;
        result.artifact_sha256=createHash('sha256').update(bytes).digest('hex');result.artifact_length=bytes.length;
      }
      process.stdout.write(JSON.stringify({ok:true,result}));
    }
  } catch(error) {
    process.stdout.write(JSON.stringify({ok:false,stage:error.captureStage || 'runtime',code:error.publicCode || null,http_status:error.httpStatus || null,error:'public_browser_unavailable_or_capture_failed'}));
  }
}
