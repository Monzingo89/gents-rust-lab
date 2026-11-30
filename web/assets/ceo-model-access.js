// Owner-selected ceilings only. Server validation and current runtime admission
// remain authoritative; discovery/presence never executes or qualifies a model.
export function prepareModelAccess(selection, stages, catalog) {
 if(!['string','number'].includes(typeof selection.max_model_calls))throw Error('Choose an integer model-call limit');
 const limit=Number(selection.max_model_calls);
 if(!Number.isSafeInteger(limit)||limit<1||limit>1024)throw Error('Choose a model-call limit from 1 to 1024');
 const tools=new Set(stages.flatMap(stage=>stage.tools));
 const result={max_model_calls:limit};
 for(const [kind,tool] of [['vision','image_review'],['transcription','audio_transcribe']]) {
  const ids=selection[`allowed_${kind}_models`]??[];
  if(!Array.isArray(ids)||ids.length>16||new Set(ids).size!==ids.length)throw Error('Select unique local model IDs');
  if(!tools.has(tool)) {if(ids.length)throw Error('Select models only for tools in the CEO plan');continue;}
  if(!ids.length)throw Error(`Select permitted local ${kind} models before preparing execution`);
  const group=catalog?.[kind];
  if(!/^[a-f0-9]{64}$/.test(group?.profile_sha256??''))throw Error('Local model choices unavailable; refresh the architecture hardware observation');
  for(const id of ids) {
   const p=group.profiles?.find(profile=>profile.model_id===id);
   const available=kind==='vision'?p?.installed&&group.isolation_supported:p?.checkpoint_present&&p.runtime_present&&p.isolation_supported;
   if(!available)throw Error('Selected local model/runtime unavailable; refresh model choices');
  }
  result[`allowed_${kind}_models`]=[...ids];result[`${kind}_profile_sha256`]=group.profile_sha256;
 }
 return result;
}
