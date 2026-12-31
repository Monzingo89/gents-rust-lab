async function call(payload,token){
 const response=await fetch('/api/requests',{method:'POST',headers:{'Content-Type':'application/json',...(token?{Authorization:'Bearer '+token}:{})},body:JSON.stringify(payload),signal:AbortSignal.timeout(13000)});
 if(!response.headers.get('content-type')?.includes('application/json'))throw Error('The request service is not configured here. Your request was not submitted.');
 const result=await response.json();
 if(!response.ok||!result.ok)throw Error(result.message||'The request was not accepted.');
 return result;
}
async function challenge(){const c=await call({type:'challenge'});if(!c.token||!Number.isFinite(c.waitMs))throw Error('Request verification is unavailable.');await new Promise(r=>setTimeout(r,Math.max(3000,c.waitMs)+100));return c;}
function errorMessage(err){return err.name==='TimeoutError'?'Delivery is uncertain. Keep your request and contact support before retrying.':err.message;}
const endpoint=document.querySelector('#endpoint-form');
endpoint?.addEventListener('submit',async e=>{
 e.preventDefault();const b=endpoint.querySelector('button'),s=document.querySelector('#endpoint-status');if(b.disabled||!endpoint.reportValidity())return;
 b.disabled=true;s.textContent='Verifying request…';
 try{const c=await challenge();const f=new FormData(endpoint);s.textContent='Sending endpoint request…';const payload={type:'endpoint',challenge:c.token,consent:true,idea:String(f.get('idea')),contract:String(f.get('contract')),website:String(f.get('website')||'')};if(f.get('replyEmail'))payload.replyEmail=String(f.get('replyEmail'));const res=await call(payload);s.textContent=res.message;endpoint.reset();}
 catch(err){s.textContent=errorMessage(err);}finally{b.disabled=false;}
});
const keyForm=document.querySelector('#key-form'),keyStart=document.querySelector('#key-start'),keySubmit=document.querySelector('#key-submit'),keyStatus=document.querySelector('#key-status');
let credential=null;
keyStart?.addEventListener('click',async()=>{
 if(keyStart.disabled||!keyForm.reportValidity())return;keyStart.disabled=true;keyStatus.textContent='Checking identity verification…';
 try{const c=await challenge();if(!c.googleClientId)throw Error('Verified account sign-in is not configured. No access request can be sent yet.');
  if(!window.google?.accounts?.id)await new Promise((resolve,reject)=>{const s=document.createElement('script');s.src='https://accounts.google.com/gsi/client';s.async=true;s.onload=resolve;s.onerror=()=>reject(Error('Google account verification could not load.'));document.head.append(s);});
  google.accounts.id.initialize({client_id:c.googleClientId,callback:res=>{credential=res.credential||null;keySubmit.disabled=!credential;keyStatus.textContent=credential?'Account selected. Send the request for manual review. Eligibility is determined by the server.':'No verified credential returned.';}});
  google.accounts.id.renderButton(document.querySelector('#google-signin'),{theme:'outline',size:'large',text:'signin_with'});
  keyStatus.textContent='Choose your approved Google account. No key is issued here.';
 }catch(err){keyStatus.textContent=errorMessage(err);keyStart.disabled=false;}
});
keyForm?.addEventListener('submit',async e=>{
 e.preventDefault();if(!credential||keySubmit.disabled||!keyForm.reportValidity())return;
 keySubmit.disabled=true;keyStatus.textContent='Verifying and sending access request…';
 try{const c=await challenge();const res=await call({type:'api-key',challenge:c.token,consent:true,website:''},credential);credential=null;keyStatus.textContent=res.message;keyForm.reset();}catch(err){keyStatus.textContent=errorMessage(err);credential=null;keyStart.disabled=false;}
});
