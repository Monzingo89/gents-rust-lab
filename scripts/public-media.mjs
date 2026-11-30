// Source acquisition only. No credentials, model calls or signature/challenge
// bypass. The caller supplies the same address-pinned, budgeted public transport.
import {createHash} from 'node:crypto';
import {publicUrl} from './public-network.mjs';
const hash = body => createHash('sha256').update(body).digest('hex');
function fail(code,status) { const error=Error(code);error.publicCode=code;error.httpStatus=status;throw error; }
export async function getPublic(url,read,headers={}) {
  let target=publicUrl(url).href;
  for(let hop=0;hop<=5;hop++) {
    const response=await read({url:target,method:'GET',headers:{accept:'*/*','accept-encoding':'identity',...headers},body:null});
    if([301,302,303,307,308].includes(response.status)) {
      const location=response.headers.location;
      if(typeof location!=='string')fail('public_redirect_unavailable');
      target=publicUrl(new URL(location,target).href).href;continue;
    }
    return {...response,url:target};
  }
  fail('public_redirect_limit');
}
export async function wholeMedia(url,maxBytes,read) {
  const chunks=[],responses=[];let total,validator,validatorHeader,finalUrl,type;
  for(let offset=0;offset<maxBytes;) {
    const last=Math.min(offset+4*1024*1024,maxBytes)-1;
    const headers={range:`bytes=${offset}-${last}`};
    if(validator)headers['if-range']=validator;
    const response=await getPublic(url,read,headers);
    if(![200,206].includes(response.status))fail('public_media_http_unavailable',response.status);
    const body=response.body;
    if(!Buffer.isBuffer(body)||body.length<1)fail('empty_public_media');
    if(response.status===200 && offset===0) {
      if(body.length>maxBytes)fail('public_media_size_limit');
      return {body,url:response.url,content_type:response.headers['content-type']||'',range_validator:'single_complete_response',responses:[observed(response)]};
    }
    if(response.status!==206)fail('public_media_range_unavailable');
    const match=/^bytes (\d+)-(\d+)\/(\d+)$/.exec(response.headers['content-range']||'');
    if(!match)fail('invalid_public_media_range');
    const [start,end,size]=match.slice(1).map(Number);
    if(![start,end,size].every(Number.isSafeInteger)||start!==offset||end<start||end>last||body.length!==end-start+1||end>=size||size>maxBytes)fail('public_media_size_or_range_limit');
    if(offset===0) {
      total=size;finalUrl=response.url;type=response.headers['content-type']||'';
      const etag=response.headers.etag;
      validatorHeader=typeof etag==='string'&&!etag.startsWith('W/')?'etag':'last-modified';
      validator=response.headers[validatorHeader];
      if(size>body.length && (typeof validator!=='string'||!validator))fail('public_media_range_identity_unavailable');
    } else if(size!==total||response.url!==finalUrl||response.headers[validatorHeader]!==validator)fail('public_media_changed_during_download');
    chunks.push(body);responses.push(observed(response));offset=end+1;
    if(offset===total)return {body:Buffer.concat(chunks,total),url:finalUrl,content_type:type,range_validator:validator?validatorHeader:'single_complete_range',responses};
  }
  fail('incomplete_public_media');
}
function observed(response) {return {url:response.url,status:response.status,body_sha256:hash(response.body),received_at:new Date().toISOString()};}
async function sources(page) {
  return await page.evaluate(()=>{
    const bounded=value=>typeof value==='string'?value.slice(0,16384):'';
    const media=[],tracks=[];
    for(const element of [...document.querySelectorAll('video,audio')].slice(0,8)) {
      for(const url of [element.currentSrc,element.src,...[...element.querySelectorAll('source')].slice(0,16).map(source=>source.src)]) {
        if(url && !media.some(source=>source.url===url))media.push({url:bounded(url),type:''});
      }
      for(const track of [...element.querySelectorAll('track')].slice(0,32)) {
        if(['captions','subtitles'].includes(track.kind))tracks.push({url:bounded(track.src),language:bounded(track.srclang).slice(0,32),label:bounded(track.label).slice(0,120),auto_generated:null});
      }
    }
    // A finite adapter for public YouTube player metadata. Ciphered/DRM or
    // challenge-protected representations remain unavailable, never bypassed.
    const player=window.ytInitialPlayerResponse;
    if(player && typeof player==='object') {
      for(const format of (player.streamingData?.formats||[]).slice(0,32)) {
        if(format.url && format.audioQuality)media.push({url:bounded(format.url),type:bounded(format.mimeType).slice(0,120)});
      }
      for(const track of (player.captions?.playerCaptionsTracklistRenderer?.captionTracks||[]).slice(0,32)) {
        tracks.push({url:bounded(track.baseUrl),language:bounded(track.languageCode).slice(0,32),label:bounded(track.name?.simpleText).slice(0,120),auto_generated:track.kind==='asr',youtube:true});
      }
    }
    return {media:media.slice(0,64),tracks:tracks.slice(0,64)};
  });
}
export async function acquireMedia(page,request,read) {
  const available=request.direct?{media:[{url:request.url,type:''}],tracks:[{url:request.url,language:null,auto_generated:null}]}:await sources(page);
  if(request.op==='captions') {
    const tracks=available.tracks.filter(track=>request.direct||!request.language||track.language===request.language);
    const track=tracks[request.track_index||0];
    if(!track)fail('public_captions_unavailable');
    const url=publicUrl(track.url);
    if(track.youtube)url.searchParams.set('fmt','json3');
    const response=await getPublic(url.href,read);
    if(response.status!==200)fail('public_captions_http_unavailable',response.status);
    if(response.body.length<1||response.body.length>1024*1024)fail('public_captions_unavailable_or_oversized');
    return {kind:'captions',artifact_bytes:response.body,language:track.language,auto_generated:track.auto_generated,
      available_tracks:tracks.length,resource_origin:publicUrl(response.url).origin,resource_url_sha256:hash(response.url),
      raw_source_sha256:hash(response.body),raw_source_bytes:response.body.length,content_type:response.headers['content-type']||'',source_text_accuracy_verified:false,
      ...(request.direct?{source_responses:[observed(response)]}:{})};
  }
  const candidates=available.media.filter(source=>{
    try {publicUrl(source.url);return !source.type||source.type.startsWith(`video/${request.format}`);}catch{return false;}
  });
  const source=candidates[request.source_index||0];
  if(!source)fail('public_downloadable_media_unavailable');
  const response=await wholeMedia(source.url,request.max_bytes||64*1024*1024,read);
  return {kind:'media_download',artifact_bytes:response.body,format:request.format,content_type:response.content_type,
    resource_origin:publicUrl(response.url).origin,resource_url_sha256:hash(response.url),range_validator:response.range_validator,
    raw_source_sha256:hash(response.body),raw_source_bytes:response.body.length,complete_response:true,playability_verified:false,
    ...(request.direct?{source_responses:response.responses}:{})};
}
