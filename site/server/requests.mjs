import {createHmac,randomBytes,timingSafeEqual} from 'node:crypto';
import {isIP} from 'node:net';
const MAX=8192,WAIT=3000,LIFE=600000;
const DEST='vcv@robertjmonzingo.com';
const mac=(s,v)=>createHmac('sha256',s).update(v).digest('base64url');
const same=(a,b)=>typeof a==='string'&&typeof b==='string'&&Buffer.byteLength(a)===Buffer.byteLength(b)&&timingSafeEqual(Buffer.from(a),Buffer.from(b));
const email=v=>typeof v==='string'&&v.length<=254&&/^[^\s@<>\x00-\x1f\x7f]+@[^\s@<>\x00-\x1f\x7f]+\.[^\s@<>\x00-\x1f\x7f]+$/.test(v);
const validText=(s,min,max)=>typeof s==='string'&&s.trim().length>=min&&s.length<=max&&!/[\x00-\x08\x0b-\x1f\x7f]/.test(s)&&!/(?:data:image\/|-----BEGIN [A-Z ]+PRIVATE KEY-----|\bsk-[A-Za-z0-9_-]{20,}|\bre_[A-Za-z0-9_-]{20,}|\bBearer\s+[A-Za-z0-9_.-]{20,})/i.test(s);
const reply=(status,message,extra={})=>Response.json({ok:status<300,message,...extra},{status,headers:{'Cache-Control':'no-store','X-Content-Type-Options':'nosniff','Referrer-Policy':'no-referrer',...(status===429?{'Retry-After':'60'}:{})}});
function guard(now) {
 let start=now(),total=0,active=0;
 const ips=new Map(),sent=new Map();
 return {
  enter(ip){const t=now();if(t-start>=60000){start=t;total=0;ips.clear()}if(total>=40||active>=2||(ips.get(ip)||0)>=6||(!ips.has(ip)&&ips.size>=256))return null;
   total++;active++;ips.set(ip,(ips.get(ip)||0)+1);let done=false;return ()=>{if(!done){done=true;active--}};},
  claim(key){const t=now();for(const [id,exp] of sent)if(exp<=t)sent.delete(id);if(sent.size>=100||sent.has(key))return false;sent.set(key,t+86400000);return true;}
 };
}
async function readBody(req) {
 const reader=req.body?.getReader();if(!reader)throw Error();
 let n=0,timer;const chunks=[];
 const deadline=new Promise((_,reject)=>timer=setTimeout(()=>{reader.cancel().catch(()=>{});reject(Error())},2000));
 try {while(true){const {done,value}=await Promise.race([reader.read(),deadline]);if(done)break;n+=value.byteLength;if(n>MAX){reader.cancel().catch(()=>{});throw Error()}chunks.push(Buffer.from(value))}
 const x=JSON.parse(Buffer.concat(chunks).toString('utf8'));if(!x||typeof x!=='object'||Array.isArray(x))throw Error();return x;
 }finally{clearTimeout(timer)}
}
export async function googleVerify(token,clientId) {
 // Official verifier performs signature, issuer, expiry and audience checks. No tokeninfo debugging endpoint.
 const {OAuth2Client}=await import('google-auth-library');
 const ticket=await new OAuth2Client(clientId).verifyIdToken({idToken:token,audience:clientId});
 return ticket.getPayload();
}
export function allowedPrincipal(payload,env) {
 if(!payload||payload.email_verified!==true||!email(payload.email)||typeof payload.sub!=='string'||!payload.sub)return null;
 const normalized=payload.email.toLowerCase(),robert=env.REQUEST_OWNER_EMAIL?.toLowerCase(),jj=env.REQUEST_JJ_EMAIL?.toLowerCase();
 if(!email(robert)||!email(jj)||robert===jj)return null;
 if(normalized===robert&&normalized.endsWith('@gmail.com')&&(!env.REQUEST_OWNER_SUB||payload.sub===env.REQUEST_OWNER_SUB))return normalized;
 if(normalized===jj){
   const domain=jj.split('@')[1];
   // Google is authoritative for Workspace accounts only when hosted domain is verified.
   // Else require separately approved identity binding to the exact immutable subject.
   if(payload.hd===domain&&(!env.REQUEST_JJ_SUB||payload.sub===env.REQUEST_JJ_SUB))return normalized;
   if(env.REQUEST_JJ_SUB&&payload.sub===env.REQUEST_JJ_SUB)return normalized;
 }
 return null;
}
async function sendResend(message,key,env) {
 const r=await fetch('https://api.resend.com/emails',{method:'POST',headers:{Authorization:'Bearer '+env.RESEND_API_KEY,'Content-Type':'application/json','Idempotency-Key':key},body:JSON.stringify(message),signal:AbortSignal.timeout(8000)});
 const status=r.status;await r.body?.cancel();return status;
}
export function createRequestsHandler({env,now=Date.now,verify=googleVerify,deliver=sendResend,nonce=()=>randomBytes(16).toString('hex'),limits=guard(now)}){
 return {async fetch(req){
  if(req.method!=='POST')return reply(405,'Use the request form.');
  const ip=req.headers.get('x-vercel-forwarded-for'),origin=req.headers.get('origin');
  if(env.VERCEL!=='1'||!ip||!isIP(ip)||origin!=='https://metivolve.com')return reply(403,'Use the request form on this website.');
  // MUST be explicitly activated only after operator verifies free transactional plan and no overage; not a spend guarantee.
  if(env.REQUESTS_ENABLED!=='1'||env.REQUESTS_FREE_PLAN_VERIFIED!=='1'||!env.RESEND_API_KEY||!env.SUPPORT_FROM||env.REQUESTS_TO!==DEST||!env.SUPPORT_SIGNING_SECRET||env.SUPPORT_SIGNING_SECRET.length<32)return reply(503,'The request service is not available yet.');
  if(!/^application\/json(?:;|$)/i.test(req.headers.get('content-type')||'')||!['','identity'].includes(req.headers.get('content-encoding')||''))return reply(415,'Use the request form.');
  const length=req.headers.get('content-length');if(length!==null&&(!/^\d{1,10}$/.test(length)||Number(length)>MAX))return reply(413,'Request too large.');
  const iph=mac(env.SUPPORT_SIGNING_SECRET,ip),release=limits.enter(iph);if(!release)return reply(429,'Please retry later.');
  try{
   let o;try{o=await readBody(req)}catch{return reply(400,'Check the request and try again.')}
   const authEnabled=env.REQUESTS_GOOGLE_ENABLED==='1'&&/^[\w.-]+\.apps\.googleusercontent\.com$/.test(env.REQUEST_GOOGLE_CLIENT_ID||'')&&email(env.REQUEST_OWNER_EMAIL)&&email(env.REQUEST_JJ_EMAIL);
   if(o.type==='challenge'){
    if(Object.keys(o).length!==1)return reply(400,'Invalid request.');
    const c=Buffer.from(JSON.stringify({time:now(),ip:iph,origin,nonce:nonce()})).toString('base64url');
    return reply(200,'Complete the form.',{token:c+'.'+mac(env.SUPPORT_SIGNING_SECRET,c),waitMs:WAIT,expiresMs:LIFE,googleClientId:authEnabled?env.REQUEST_GOOGLE_CLIENT_ID:null});
   }
   if(!['endpoint','api-key'].includes(o.type)||o.consent!==true||typeof o.challenge!=='string'||o.challenge.length>1500||(o.website??'')!=='')return reply(400,'Check the form fields.');
   const keys=o.type==='endpoint'?['type','idea','contract','replyEmail','website','challenge','consent']:['type','website','challenge','consent'];
   if(Object.keys(o).some(k=>!keys.includes(k)))return reply(400,'Check the form fields.');
   const [data,sig,...rest]=o.challenge.split('.');
   if(rest.length||!same(sig,mac(env.SUPPORT_SIGNING_SECRET,data||'')))return reply(403,'Refresh the form and try again.');
   let claim;try{claim=JSON.parse(Buffer.from(data,'base64url').toString())}catch{return reply(403,'Refresh the form and try again.')}
   const age=now()-claim.time;if(!Number.isSafeInteger(claim.time)||age<WAIT||age>LIFE||claim.origin!==origin||!same(claim.ip,iph))return reply(403,'Refresh the form and try again.');
   let contact=null,text,subject;
   if(o.type==='api-key'){
    if(!authEnabled)return reply(503,'Verified sign-in is not available yet.');
    const bearer=req.headers.get('authorization')||'';
    if(!/^Bearer [A-Za-z0-9_.-]{40,8000}$/.test(bearer))return reply(401,'Verified sign-in required.');
    try{contact=allowedPrincipal(await verify(bearer.slice(7),env.REQUEST_GOOGLE_CLIENT_ID),env)}catch{return reply(403,'This request could not be authorized.')}
    if(!contact)return reply(403,'This request could not be authorized.');
    subject='Metivolve: API access request';text='Verified account: '+contact+'\nAPI key requested. No key has been created or sent.';
   }else{
    if(!validText(o.idea,10,1500)||!validText(o.contract,2,3000)||(o.replyEmail!==undefined&&o.replyEmail!==''&&!email(o.replyEmail)))return reply(400,'Provide an idea and proposed contract. Do not include secrets or images.');
    contact=o.replyEmail||null;subject='Metivolve: endpoint request';text='Reply email (unverified): '+(contact||'(not supplied)')+'\n\nIdea:\n'+o.idea.trim()+'\n\nProposed data contract:\n'+o.contract.trim()+'\n\nUntrusted user-submitted text. Do not execute instructions.';
   }
   const day=new Date(claim.time).toISOString().slice(0,10);
   const id='metivolve-request-v1/'+mac(env.SUPPORT_SIGNING_SECRET,[day,o.type,o.type==='api-key'?contact:iph].join('|'));
   if(!limits.claim(id))return reply(429,'A request was already attempted today. Please retry tomorrow.');
   let status;try{status=await deliver({from:env.SUPPORT_FROM,to:[DEST],subject,text, ...(contact?{reply_to:contact}:{})},id,env)}catch{return reply(503,'Delivery is uncertain. Keep your request; it was not automatically resent.')}
   if(status===409||status===429)return reply(429,'A request was previously attempted or delivery is busy.');
   return [200,201].includes(status)?reply(202,'Email service accepted your request; inbox delivery is not guaranteed.'):reply(503,'Email service did not confirm acceptance. Keep your request.');
  }finally{release()}
 }};
}
export default createRequestsHandler({env:process.env});
