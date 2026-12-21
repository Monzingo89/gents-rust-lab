import {workspaceNavigation,taskMilestone,milestones,safeAnswer} from './assets/workbench.js';
import {mountBasicAnswers} from './assets/basic-answers.js';
import {localComputerPanel} from './assets/local-computer-check.js';
import {architectureReviewPanel} from './assets/architecture-review.js';
import {appendInvocation} from './assets/owned-invocations.js';
import {selectionInvocations} from './assets/owned-selection.js';
import {ownedDiscovery} from './assets/owned-discovery.js';
import {prepareSourceFiles} from './assets/ceo-source-files.js';
import {prepareCeoExecution,confirmFrozenCeoJob} from './assets/ceo-execution.js';
import {ownerAuthorization,supportsApprovedWorkflow,authorizationDescription,sameApprovalContext} from './assets/owner-authorization.js';
import {characters,activityRole,modelKey,positionKey,appearanceKey,avatarForPosition,uniqueCrewLooks,spriteSheets,spriteCell,opaqueBounds,previewPosition,spriteContains} from './gent-avatars.js';
import {renderTower} from './assets/tower-scene.js';
import {towerFloors} from './assets/tower-layout.js';
import {officeAssignment} from './assets/office-activity.js';
import {dashboardDetail,screenDefinitions} from './assets/office-dashboards.js';
const $=id=>document.getElementById(id);
const params=new URLSearchParams(location.search);
const publicPreview=import.meta.env?.VITE_GENTS_PUBLIC_PREVIEW==='1'||params.get('preview')==='1';
let nextBuildingFloor=null,localTaskId=null,localTaskPoll=null,localTaskBusy=false,runStatus='',observatory=null;
const navigation=workspaceNavigation({nav:$('workspace-nav'),workspace:$('workspace'),onChange:()=>{clearHover();closeDashboard();}});

let avatarChoices={};
try{const saved=JSON.parse(localStorage.getItem('gents:unique-crew:v2')||'{}');if(saved&&typeof saved==='object'&&!Array.isArray(saved))avatarChoices=saved;}catch{}
const spriteFrames=new Map();
let spriteLoading=false;
function ensureSprites(){
if(spriteLoading)return;spriteLoading=true;
for(const [sheetIndex,src] of spriteSheets.entries()){
 const image=new Image();image.onload=()=>{
  const scratch=document.createElement('canvas');scratch.width=image.naturalWidth;scratch.height=image.naturalHeight;
  const context=scratch.getContext('2d',{willReadFrequently:true});context.drawImage(image,0,0);
  const {data}=context.getImageData(0,0,scratch.width,scratch.height);
  for(let cell=0;cell<4;cell++){const index=sheetIndex*4+cell; spriteFrames.set(characters[index].id,{image,data,width:scratch.width,...opaqueBounds(data,scratch.width,spriteCell(index,scratch.width,scratch.height))});}
 };image.src=src;
}
}
let crewLooks=new Map();
const characterFor=(id,phase=null)=>{
 const agent=phase?null:sprites.find(s=>positionKey(s.id)===positionKey(id)&&s.role==='worker')||sprites.find(s=>positionKey(s.id)===positionKey(id));
 return crewLooks.get(appearanceKey(agent?.id||id,agent?.role||phase))||avatarForPosition(id,phase,avatarChoices);
};
function assignCrewLooks(){crewLooks=uniqueCrewLooks(sprites,avatarChoices);}
// A phone's localhost is the phone, not the laptop. Always use this page's origin.
let base=['http:','https:'].includes(location.protocol)?location.origin:'http://127.0.0.1:8788';
$('base').value=base;
let config=null,runId=null,events=[],observability=null,seen=0,poll=null,token='',sprites=[],working=false,pending=null,runStarted=0,runHistory=[],activeGent=null,hoverGent=null,drawerPinned=false;
let companyId='we-need-gents-lc',companyState=null,attention=null,attentionRun=null,backendOnline=false,followCompany=true,mobileAccessMode=false,conferenceUntil=0;
const lines=id=>$(id).value.split('\n').map(x=>x.trim()).filter(Boolean);
const runKey=()=>`gents-run:${base}:${companyId}`;
const rooms={planning:[3,3],library:[7.5,3],training:[10.4,3],meeting:[3,8.5],workshop:[3,9],review:[9,9],sleep:[6,6],done:[6,6],routing:[5,2],judging:[10,9],operations:[6,6]};
const colors=['#9de3bf','#e4b4ff','#ffcf8d','#8ed6ff','#f89dbe','#e7e794','#a2a3ff','#77d8d4'];
const canvas=$('office'),ctx=canvas.getContext('2d');
let towerFilter='all',hoverFloor=null,walkingPreview=false,tourMode=new URLSearchParams(location.search).get('tour')==='1';
let officeTelemetry={available:false},officePollBusy=false,selectedDashboard=null,dashboardPinned=false;
const motionPreference=matchMedia('(prefers-reduced-motion: reduce)');
document.documentElement.classList.add('tower-theme');
document.querySelector('.floor-chip').hidden=true;
document.querySelector('.rotate-hint').textContent='SELECT A WINDOW BAND TO ENTER A FLOOR';
canvas.setAttribute('aria-label','Open-front Gents tower with an MCP server basement below the lobby, laboratory, conference, recharge, operations, engineering, libraries, CFO, CEO, and Local Executive rooms.');
const floorControl=document.createElement('nav');floorControl.className='tower-floor-controls';floorControl.setAttribute('aria-label','Skyscraper floors');
for(const [value,label]of [['all','← Building exterior'],...towerFloors.map(f=>[String(f.id),`${f.id===0?'B1':String(f.id).padStart(2,'0')} ${f.name}`])]){
 const button=document.createElement('button');button.type='button';button.textContent=label;button.dataset.floor=value;button.setAttribute('aria-pressed',String(value==='all'));
 button.onclick=()=>selectTowerFloor(value);floorControl.append(button);
}
canvas.parentElement.before(floorControl);
const towerSummary=document.createElement('p');towerSummary.className='tower-summary';towerSummary.id='tower-summary';towerSummary.setAttribute('aria-live','polite');floorControl.before(towerSummary);
const walkingControls=document.createElement('div');walkingControls.className='walking-controls';walkingControls.innerHTML='<button type="button" id="office-tour" aria-pressed="false">Office activity</button><button type="button" id="preview-walking" aria-pressed="false" disabled>Preview walking</button><span id="walking-note">Select a window band or floor to enter the building.</span><strong id="walking-preview-warning" hidden>VISUAL PREVIEW ONLY — no models or tasks are started.</strong>';floorControl.after(walkingControls);
function selectTowerFloor(value){
 towerFilter=String(value);walkingPreview=false;clearHover();closeDashboard();
 floorControl.querySelectorAll('button').forEach(b=>b.setAttribute('aria-pressed',String(b.dataset.floor===towerFilter)));
 const canPreview=!['all','0','1','4'].includes(String(value));$('preview-walking').disabled=!canPreview;$('preview-walking').setAttribute('aria-pressed','false');$('walking-preview-warning').hidden=true;
 $('walking-note').textContent=value==='all'?'Select a window band or floor to enter the building.':String(value)==='4'?'Deep recharge gallery · every sleeping Gent has a visible pod.':String(value)==='1'?'Grand hotel lobby · Peacock Reception is always staffed.':'Deep purpose-built floor · active Gents are shown in their assigned room.';
 if(tourMode)$('walking-note').textContent='Working, seated and recharging Gents · hover a screen for live measurements.';
 const zoom=value!=='all'&&matchMedia('(max-width:760px)').matches?200:100;
 $('office-zoom').value=String(zoom);$('office-zoom-value').textContent=`${zoom}%`;canvas.style.width=`${zoom}%`;
 canvas.parentElement.scrollLeft=0;document.querySelector('.rotate-hint').textContent=value==='all'?'SELECT A WINDOW BAND TO ENTER A FLOOR':'SELECT A GENT / POD TO INSPECT';
 if(value!=='all')canvas.parentElement.scrollIntoView({behavior:motionPreference.matches?'instant':'smooth',block:'start'});
 observabilityFloor.hidden=value!=='12';
 ceoPlanningPanel.hidden=value!=='10'||!config?.company_mode;
 if(value==='10'&&config?.company_mode)loadCeoSessions();
 updateDashboardControls();
}
$('preview-walking').onclick=()=>{walkingPreview=!walkingPreview;$('preview-walking').setAttribute('aria-pressed',String(walkingPreview));$('walking-preview-warning').hidden=!walkingPreview;clearHover();};
$('office-tour').onclick=()=>setOfficeTour(!tourMode);
function setOfficeTour(active){
 const previous=tourMode;tourMode=active;walkingPreview=false;clearHover();
 document.body.classList.toggle('office-tour',active);$('office-tour').setAttribute('aria-pressed',String(active));$('preview-walking').hidden=active;$('walking-preview-warning').hidden=true;
 $('walking-note').textContent=active?'Working, seated and recharging Gents · hover a screen for live measurements.':'Select a window band or floor to enter the building.';
 const url=new URL(location.href);if(active)url.searchParams.set('tour','1');else url.searchParams.delete('tour');history.replaceState(null,'',url);
 if(active){clearTimeout(poll);$('attention-panel').hidden=true;}else if(previous&&config){if(working)tick();else syncCompanyView();}
 manifestSignature='';if(config)updateSignal();
}
const crewManifest=document.createElement('details');crewManifest.className='crew-manifest';crewManifest.innerHTML='<summary>Crew manifest · select a Gent</summary><div class="crew-manifest-list"></div>';canvas.parentElement.after(crewManifest);
let manifestSignature='';
function updateCrewManifest(){
 const signature=sprites.map(s=>`${s.id}:${s.role}:${s.busy}:${s.visualState}:${characterFor(s.id,s.role)?.id}`).join('|');if(signature===manifestSignature)return;manifestSignature=signature;
 crewManifest.querySelector('summary').textContent=`Crew manifest · ${sprites.length} distinct Gents`;
 crewManifest.querySelector('div').replaceChildren(...sprites.map((s,i)=>{
  const look=characterFor(s.id,s.role),button=document.createElement('button');button.type='button';button.dataset.crewKey=`${s.id}:${s.role}`;button.dataset.character=look.id;
  const img=document.createElement('img');img.src=look.src;img.alt='';img.loading='lazy';img.decoding='async';
  const info=document.createElement('span'),name=document.createElement('strong'),state=document.createElement('small');name.textContent=`${s.id.replace(' Gent','')} · ${s.role}`;const assignment=officeAssignment(s,i);state.textContent=`${look.name} / ${tourMode?`${assignment.state} · floor ${assignment.floor}`:s.busy?'At work':'At assigned workstation'}`;
  info.append(name,state);button.append(img,info);button.onclick=()=>showGent(s.id,true,s.role);return button;
 }));
}
const zoomControl=document.createElement('label');zoomControl.className='office-zoom';
zoomControl.innerHTML='Scene scale <input id="office-zoom" type="range" min="100" max="300" step="25" value="100" aria-label="Office zoom"><output id="office-zoom-value">100%</output><span>Select a floor for a close-up. Swipe to pan; tap a Gent or sleep pod.</span>';
canvas.parentElement.before(zoomControl);
const mobileMission=document.createElement('details');mobileMission.className='mobile-mission';mobileMission.innerHTML='<summary>Current mission</summary><p id="mobile-task-text">No active job</p>';
zoomControl.before(mobileMission);
const observabilityFloor=document.createElement('section');observabilityFloor.className='observability-floor';observabilityFloor.hidden=true;observabilityFloor.innerHTML='<div class="observability-heading"><div><small>FLOOR 12 / CTO OPERATIONS</small><h3>Run telemetry</h3></div><span id="assurance-state">Connected harness only</span></div><div id="trace-summary" class="trace-summary"></div><div class="trace-columns"><section><h4>Model calls</h4><div id="trace-calls"></div></section><section><h4>Context handoffs</h4><div id="trace-handoffs"></div></section><section><h4>Issues → feedback</h4><div id="trace-issues"></div></section></div>';
canvas.parentElement.after(observabilityFloor);
const mcpFloor=document.createElement('section');mcpFloor.className='mcp-floor';mcpFloor.hidden=true;
mcpFloor.innerHTML='<small>B1 / LOCAL MCP SERVER</small><h3>Functions & execution boundaries</h3><p id="mcp-state">Loading the Rust implementation catalog…</p><p>Catalog entries describe implemented functions. An agent can call only the subset granted by its current run policy and phase. Transport changes do not change authority.</p><div id="mcp-functions"></div><h3>Owned component library</h3><p>Stored source interfaces and historical fixture snapshots. Open a component to inspect its function schemas and source/API identities. Invocation still needs owner-prepared source bindings and current run approval.</p><button type="button" id="owned-discovery-refresh">Refresh owned interfaces</button><p id="owned-discovery-status" role="status"></p><div id="owned-discovery-catalog"></div>';
$('page-mcp').querySelector('.systems-grid').after(mcpFloor);
async function loadMcpCatalog(){
 try{
  const catalog=await api('/api/mcp/catalog');
  $('mcp-transport').textContent=Array.isArray(catalog.transports)?catalog.transports.map(String).join(' · '):'Unavailable';
  $('mcp-state').textContent=`${catalog.server} · ${catalog.protocol_version} · ${catalog.tools.length} functions · transports: ${catalog.transports.join(' / ')} · harness: ${catalog.harness_transport} · local tools have zero provider charges`;
  $('mcp-functions').replaceChildren(...catalog.tools.map(tool=>{
   const details=document.createElement('details'),summary=document.createElement('summary'),description=document.createElement('p'),boundary=document.createElement('p'),schema=document.createElement('pre');
   summary.textContent=tool.name;description.textContent=tool.description;
   boundary.textContent=`Source: ${tool.source} · phases: ${tool.phases.join(', ')} · read only: ${tool.read_only} · deterministic: ${tool.deterministic===true} · receipt-bound data: ${(tool.data_input_fields||[]).join(', ')||'none'} · request file fields: ${(tool.file_input_fields||[]).join(', ')||'none'} · external effects: ${tool.external_effects}`;
   if(tool.runtime_requirements)boundary.textContent+=` · installed Rust compiler: ${tool.runtime_requirements.installed_rustc?'required':'not required'} · native exchange deadline: ${tool.runtime_requirements.call_timeout_seconds}s`;
   schema.textContent=JSON.stringify(tool.inputSchema,null,2);
   const inputs=document.createElement('details'),inputTitle=document.createElement('summary');inputTitle.textContent='Input schema';inputs.append(inputTitle,schema);
   const outputs=document.createElement('details'),outputTitle=document.createElement('summary'),resultSchema=document.createElement('pre');outputTitle.textContent='Native result schema';resultSchema.textContent=tool.resultSchema?JSON.stringify(tool.resultSchema,null,2):'No static result schema declared; actual native results remain authoritative.';outputs.append(outputTitle,resultSchema);
   details.append(summary,description,boundary,inputs,outputs);return details;
  }));
 }catch(e){$('mcp-state').textContent=`Catalog unavailable: ${e.message}`;$('mcp-functions').replaceChildren();}
}
const ceoPlanningPanel=document.createElement('section');ceoPlanningPanel.className='mcp-floor';ceoPlanningPanel.hidden=true;
ceoPlanningPanel.innerHTML='<small>CEO / LOCAL PLANNING</small><h3>Plan with the CEO</h3><p>Clarify the task, then review proposed agents, tools and the definition of done. Planning creates a draft; execution uses the approved company workflow.</p><label>Saved CEO conversations<select id="ceo-plan-sessions"><option value="">Select a saved conversation</option></select></label><button type="button" id="ceo-plan-abandon" hidden>Abandon pending turn</button><form id="ceo-plan-form"><label class="consent"><input type="checkbox" id="ceo-reasoning-only">Text-only planning · no files or tools (fixed for this conversation)</label><label>Your requirements<textarea id="ceo-plan-message" maxlength="4000" required></textarea></label><label class="consent"><input type="checkbox" id="ceo-separate-duties">For native data-to-file work, keep analysis and file writing with different agents.</label><p>This requirement is fixed once selected for a conversation.</p><label>Attach local JSON tables<input id="ceo-source-files" type="file" accept=".json,application/json" multiple></label><p>Up to eight files, 8192 bytes each and 32768 bytes total. Flat scalar records only. Files stay on this computer; exact bytes are copied into the run after approval. Start a new conversation to change attached files.</p><pre id="ceo-source-file-manifest"></pre><details><summary>Exact source inputs (optional)</summary><p>Attach exact read-only tool inputs once. The CEO selects agents and output checks while the host preserves these values. Input IDs are immutable within this conversation. For a dependent input, explicitly declare derived_fields with empty placeholders; the CEO must reference verified native sources for those fields.</p><label>Source input declarations<textarea id="ceo-inputs" spellcheck="false">[]</textarea></label></details><details><summary>Owned interfaces for this conversation (optional)</summary><p>Select up to four previously reviewed local components before starting. The CEO receives function schemas and identities only. Selection stays fixed in this conversation; it does not grant execution. Add exact invocation data below; the host retains source bytes separately and stages them only after approval.</p><button type="button" id="ceo-discovery-refresh">Refresh available interfaces</button><p id="ceo-discovery-status" role="status">Refresh to inspect available local interfaces.</p><div id="ceo-discovery-choices"></div><label>Owned invocation inputs (JSON array)<textarea id="ceo-owned-invocations" spellcheck="false">[]</textarea></label><p>Each entry has id, component_id, function and a positional arguments array. Use the schemas above and replace the empty arguments before sending. Integer values use decimal strings. Add inputs during clarification; retained input IDs cannot change. Source bytes and assigned actors are resolved by the host.</p></details><button id="ceo-plan-send" type="submit">Discuss with local CEO</button><button id="ceo-plan-new" type="button">New conversation</button></form><p id="ceo-plan-status" role="status">No planning session started.</p><div id="ceo-plan-transcript"></div><details id="ceo-plan-attempts" hidden><summary>Local planning attempts and validation</summary><pre id="ceo-plan-attempt-log"></pre></details><section id="ceo-execution" hidden><h4>Review execution</h4><p>Agents receive only their assigned tools and permitted handoffs. Execution stays local. Tool-enabled flow uses independent local review. New guided reasoning plans include a separately pinned local reviewer. Every frozen criterion must pass; peer agreement alone cannot complete the task. For an exact source-to-file guarantee, add a native artifact binding; a model review alone cannot establish byte-for-byte correctness.</p><details><summary>CEO-proposed artifact checks (review or edit)</summary><label>Source arguments, output projection and destination for your review<textarea id="ceo-bindings" spellcheck="false">[]</textarea></label></details><label>Tool authorization<select id="ceo-authorization"><option value="model_review">Review each proposed operation</option><option value="approved_workflow" disabled>Execute exact approved native steps</option></select></label><p id="ceo-authorization-description"></p><button type="button" id="ceo-prepare">Prepare frozen execution review</button><div id="ceo-execution-summary"></div><details id="ceo-execution-details" hidden><summary>Exact frozen scope and permissions</summary><pre id="ceo-execution-review"></pre></details><label id="ceo-execution-consent-label" class="consent" hidden><input type="checkbox" id="ceo-execution-consent">I approve this exact frozen scope, agent tools, authorization mode and definition of done.</label><button type="button" id="ceo-execute" hidden disabled>Approve and start locally</button></section>';
const factoryData=document.createElement('label');factoryData.innerHTML='Data used for this task<select id="ceo-data-classification"><option value="">Choose the data scope</option><option value="synthetic">Made-up test data</option><option value="public">Public information</option><option value="confidential">Private information · control review required</option><option value="regulated">Regulated information · control review required</option></select>';ceoPlanningPanel.querySelector('#ceo-prepare').before(factoryData);
mountBasicAnswers($('local-basic-answers'));
canvas.parentElement.after(ceoPlanningPanel);
const architecturePanel=architectureReviewPanel({request:(path,options)=>api(path,options),context:()=>({company:companyId,session:ceoSession,revision:ceoRevision,visible:!ceoPlanningPanel.hidden}),invalidate:()=>clearCeoReview()});
ceoPlanningPanel.querySelector('#ceo-execution').before(architecturePanel.element);
let ceoSession=null,ceoRevision=0,ceoState=null,ceoReview=null,ceoBusy=false;
const localComputer=localComputerPanel({request:(path,options)=>api(path,options),context:()=>({company:companyId,config}),onBrief:brief=>{if(ceoSession)throw Error('Start a new CEO conversation before loading this brief.');$('ceo-plan-message').value=`Goal: ${brief.goal}\nDeliverable: ${brief.output}\nDone when: ${brief.definition_of_done}`;}});ceoPlanningPanel.querySelector('#ceo-plan-form').before(localComputer.element);
const ownedSelectionPanel=document.createElement('section');ownedSelectionPanel.hidden=true;
ownedSelectionPanel.innerHTML='<label>Data for CEO tool selection (JSON object)<textarea id="ceo-owned-data" spellcheck="false">{}</textarea></label><p>Select the owned libraries above, supply named data here, and leave invocation inputs empty for the CEO to propose calls. Integer arguments use decimal strings. Data is fixed once captured.</p><section id="ceo-owned-selection-review" hidden><h4>CEO-proposed calls</h4><p>Review the exact calls below. Copying them prepares source-held inputs for the next planning turn. Agents, dependencies and final execution still require review and approval.</p><pre id="ceo-owned-selection-detail"></pre><button id="ceo-owned-selection-use" type="button">Use these calls for preparation</button></section>';
$('ceo-owned-invocations').closest('label').after(ownedSelectionPanel);
$('ceo-owned-data').oninput=()=>{ownedInvocationEdited();$('ceo-owned-selection-review').hidden=true;};
$('ceo-owned-selection-use').onclick=()=>{try{if(ceoBusy)throw Error('Wait for the current planning turn');$('ceo-owned-invocations').value=JSON.stringify(selectionInvocations(ceoState,$('ceo-owned-data').value),null,2);ownedInvocationEdited();$('ceo-owned-selection-use').disabled=true;$('ceo-plan-status').textContent='Calls copied for your review. Send your next message to prepare them and continue planning.';}catch(e){$('ceo-plan-status').textContent=e.message;}};

const componentDiscovery=ownedDiscovery({catalog:$('owned-discovery-catalog'),choices:$('ceo-discovery-choices'),status:$('owned-discovery-status'),planningStatus:$('ceo-discovery-status'),fetchCatalog:()=>api(`/api/companies/${encodeURIComponent(companyId)}/components`),locked:()=>ceoRevision>0||ceoBusy,addInvocation:(entry,fn)=>{if(ceoBusy)throw Error('Wait for the current planning turn');$('ceo-owned-invocations').value=JSON.stringify(appendInvocation($('ceo-owned-invocations').value,entry,fn),null,2);ownedInvocationEdited();}});
$('owned-discovery-refresh').onclick=()=>{if(config)componentDiscovery.load();};
$('ceo-discovery-refresh').onclick=()=>componentDiscovery.load();
function resetOwnedSelection(){$('ceo-owned-data').value='{}';$('ceo-owned-data').disabled=false;$('ceo-owned-selection-review').hidden=true;$('ceo-owned-selection-detail').textContent='';$('ceo-owned-selection-use').disabled=false;}
function ownedInvocationEdited(){clearCeoReview();$('ceo-execution').hidden=true;}
$('ceo-owned-invocations').oninput=ownedInvocationEdited;
function clearCeoReview(){ceoReview=null;$('ceo-execution-summary').replaceChildren();$('ceo-execution-details').hidden=true;$('ceo-execution-review').textContent='';$('ceo-execution-consent').checked=false;$('ceo-execution-consent-label').hidden=true;$('ceo-execute').hidden=true;$('ceo-execute').disabled=true;}
function approvalContext(){return {base,companyId,session:ceoSession,revision:ceoRevision,bindingsText:$('ceo-bindings').value,authorizationMode:$('ceo-authorization').value,dataClassification:$('ceo-data-classification').value,architectureAssessment:architecturePanel.latest()?.id??''};}
function updateCeoAuthorization(){let eligible=false;try{eligible=supportsApprovedWorkflow(prepareCeoExecution(ceoState,JSON.parse($('ceo-bindings').value),config.agents.map(a=>a.id)));}catch{}$('ceo-authorization').querySelector('option[value="approved_workflow"]').disabled=!eligible;if(!eligible)$('ceo-authorization').value='model_review';$('ceo-authorization-description').textContent=authorizationDescription($('ceo-authorization').value)+(eligible?'':' Exact native steps become available when this plan has native output checks; source-authoring plans use operation review.');}
$('ceo-bindings').oninput=()=>{clearCeoReview();updateCeoAuthorization();};
$('ceo-authorization').onchange=()=>{clearCeoReview();updateCeoAuthorization();};
$('ceo-data-classification').onchange=()=>clearCeoReview();
updateCeoAuthorization();
$('ceo-execution-consent').onchange=()=>{$('ceo-execute').disabled=!$('ceo-execution-consent').checked||ceoBusy;};
$('ceo-prepare').onclick=async()=>{
 if(ceoBusy)return;ceoBusy=true;clearCeoReview();$('ceo-prepare').disabled=true;
 const context=approvalContext();
 try{
  if(!config?.local_only||!config?.company_tools)throw Error('This execution path requires the local tool-enabled company');
  const assessed=architecturePanel.latest();
  if(!assessed||assessed.status!=='ready_for_owner_review')throw Error('Ask the CEO and local judge to review this plan first.');
  if(!context.dataClassification)throw Error('Choose whether the task uses test, public, private or regulated information.');
  const prepared=await api(`/api/companies/${encodeURIComponent(context.companyId)}/planning/${context.session}/prepare-guided`,{method:'POST',body:JSON.stringify({expected_revision:context.revision,architecture_assessment:context.architectureAssessment,data_classification:context.dataClassification,artifact_bindings:JSON.parse(context.bindingsText)})});
  const draft=ownerAuthorization(prepared.draft,context.authorizationMode);
  const scopedRun=crypto.randomUUID();
  const state=await api(`/api/companies/${encodeURIComponent(context.companyId)}`,{method:'POST',body:JSON.stringify({op:'intake',run_id:scopedRun,intake:draft.intake})});
  if(!sameApprovalContext(context,approvalContext()))throw Error('Planning scope, artifact checks or authorization changed; prepare a new review');
  ceoReview={...confirmFrozenCeoJob(draft,state.jobs.find(j=>j.run_id===scopedRun)),...context,key:crypto.randomUUID(),approved:false,installed:false};
  const identity=document.createElement('p');identity.textContent=`Run ${ceoReview.run} · draft · $0 provider budget · factory: ${prepared.blueprint.architecture.id} · checks: ${ceoReview.intake.artifact_binding_origin==='ceo_native_contracts'?'CEO proposal':'operator edits'}`;
  const acceptance=document.createElement('p');acceptance.textContent=prepared.candidate_only?'Reasoning candidate only. Independent final acceptance is still required; this run cannot declare the task complete.':'Completion requires independent review and any frozen native checks.';
  if(draft.intake.reasoning_acceptance){const review=draft.intake.reasoning_acceptance;acceptance.textContent=`Independent local reviewer: ${review.reviewer.id}. Reads your original input and final candidate from: ${review.candidate_from.join(', ')}. No tools or historical memory. One review attempt; interruption requires inspection. Every criterion and native receipt gate must pass before completion.`;}
  const mode=document.createElement('p');mode.textContent=`Tool authorization: ${authorizationDescription(ceoReview.owner_authorization_mode)}`;
  const digest=document.createElement('p');digest.textContent=`Approval digest: ${ceoReview.digest}`;
  const sourceFiles=document.createElement('ul');for(const file of [...(ceoReview.intake.ceo_source_files??[]),...(ceoReview.intake.ceo_owned_invocations??[]).map(m=>({path:m.source_path,bytes:m.bytes,sha256:m.source_sha256}))]){const row=document.createElement('li');row.textContent=`Attached input: ${file.path} · ${file.bytes} bytes · SHA-256 ${file.sha256}`;sourceFiles.append(row);}
  for(const call of ceoReview.intake.required_owned_rust_calls??[]){const row=document.createElement('li');row.textContent=`Owned invocation ${call.id}: ${call.actor} calls ${call.function} · API ${call.api_sha256} · input SHA-256 ${call.input_sha256}`;sourceFiles.append(row);}
  const completion=document.createElement('ul');for(const criterion of ceoReview.criteria){const li=document.createElement('li');li.textContent=criterion;completion.append(li);}
  const team=ceoReview.intake.ceo_plan.assignments.map((stage,index)=>{const row=document.createElement('p');row.textContent=`${index+1}. ${stage.actor}: ${stage.task} Tools: ${ceoReview.policy.grants[stage.actor].tools.join(', ')||'none (reasoning only)' }. Receives accepted work from: ${ceoReview.policy.grants[stage.actor].memory_from.join(', ')||'no earlier agents'}.`;return row;});
  $('ceo-execution-summary').replaceChildren(identity,acceptance,mode,digest,sourceFiles,...team,completion);$('ceo-execution-details').hidden=false;
  $('ceo-execution-review').textContent=JSON.stringify({run:ceoReview.run,digest:ceoReview.digest,owner_authorization_mode:ceoReview.owner_authorization_mode,intake:ceoReview.intake,agent_policy:ceoReview.policy},null,2);
  $('ceo-execution-consent-label').hidden=false;$('ceo-execute').hidden=false;
 }catch(e){$('ceo-plan-status').textContent=`Execution review unavailable: ${e.message}`;}finally{ceoBusy=false;$('ceo-prepare').disabled=false;}
};
$('ceo-execute').onclick=async()=>{
 if(ceoBusy||!ceoReview||!$('ceo-execution-consent').checked)return;
 const review=ceoReview;
 if(working){$('ceo-plan-status').textContent='Finish or cancel the active run before starting another';return;}
 try{
  if(!sameApprovalContext(review,approvalContext()))throw Error('Scope, artifact checks or authorization changed; prepare a new review');
  ceoBusy=true;$('ceo-execute').disabled=true;working=true;$('run').disabled=true;
  const path=`/api/companies/${encodeURIComponent(review.companyId)}`;
  if(!review.approved){await api(path,{method:'POST',body:JSON.stringify({op:'approve',run_id:review.run,digest:review.digest})});review.approved=true;}
  if(!review.installed){await api(path,{method:'POST',body:JSON.stringify({op:'governance_install',run_id:review.run,expected_revision:0,policy:review.policy})});review.installed=true;}
  const admitted=await api('/api/runs',{method:'POST',headers:{'Idempotency-Key':review.key},body:JSON.stringify({company_id:review.companyId,run_id:review.run,task:review.task,definition_of_done:review.criteria,consent:false})});
  events=[];seen=0;runStarted=Date.now();runStatus='running';runId=admitted.id;localStorage.setItem(runKey(),runId);$('task').value=review.task;$('judgement').textContent='';$('status').textContent='Reviewed CEO plan admitted';$('cancel').disabled=false;render();poll=setTimeout(tick,100);clearCeoReview();refreshHistory().catch(error);
 }catch(e){$('ceo-plan-status').textContent=`Execution unavailable: ${e.message}`;finish();}finally{ceoBusy=false;$('ceo-execute').disabled=!$('ceo-execution-consent').checked;}
};
$('ceo-plan-new').onclick=()=>{if(ceoBusy)return;$('ceo-data-classification').value='';ceoState=null;componentDiscovery.reset();resetOwnedSelection();$('ceo-owned-invocations').value='[]';$('ceo-authorization').value='model_review';updateCeoAuthorization();$('ceo-plan-attempts').hidden=true;$('ceo-plan-attempt-log').textContent='';$('ceo-inputs').value='[]';$('ceo-source-files').value='';$('ceo-source-files').disabled=false;$('ceo-source-file-manifest').textContent='';$('ceo-reasoning-only').checked=false;$('ceo-reasoning-only').disabled=false;$('ceo-separate-duties').checked=false;$('ceo-separate-duties').disabled=false;$('ceo-bindings').value='[]';clearCeoReview();$('ceo-execution').hidden=true;ceoSession=null;ceoRevision=0;architecturePanel.update(null);$('ceo-plan-abandon').hidden=true;$('ceo-plan-transcript').replaceChildren();$('ceo-plan-status').textContent='New conversation. Tell the CEO your goal.';$('ceo-plan-send').disabled=false;};
function renderCeoSession(state){
 architecturePanel.update(state);
 $('ceo-owned-data').value=JSON.stringify(state.owned_argument_data??{},null,2);$('ceo-owned-data').disabled=Boolean(state.owned_argument_data);$('ceo-owned-selection-review').hidden=!state.pending_owned_selection;$('ceo-owned-selection-detail').textContent=state.pending_owned_selection?JSON.stringify(state.pending_owned_selection,null,2):'';$('ceo-owned-selection-use').disabled=false;
 ceoState=state;$('ceo-reasoning-only').checked=state.planning_mode==='reasoning';$('ceo-reasoning-only').disabled=state.revision>0;$('ceo-owned-invocations').value=JSON.stringify((state.owned_invocations??[]).map(m=>m.invocation),null,2);ceoRevision=state.revision;componentDiscovery.restore(state.owned_component_catalog);$('ceo-authorization').value='model_review';clearCeoReview();$('ceo-separate-duties').checked=state.planning_constraints?.separate_source_writers===true;$('ceo-separate-duties').disabled=Boolean(state.planning_constraints);$('ceo-plan-attempts').hidden=!state.attempts?.length;$('ceo-plan-attempt-log').textContent=JSON.stringify(state.attempts??[],null,2);$('ceo-inputs').value=JSON.stringify(state.source_inputs??[],null,2);$('ceo-bindings').value=JSON.stringify(state.proposed_artifact_bindings??[],null,2);$('ceo-execution').hidden=state.status!=='ready';updateCeoAuthorization();
 $('ceo-source-files').disabled=state.revision>0;$('ceo-source-file-manifest').textContent=state.source_files?.length?JSON.stringify(state.source_files,null,2):'';
 ceoRevision=state.revision;$('ceo-plan-status').textContent=`Session ${ceoSession} · ${state.status}${state.error?` · ${state.error}`:''}${state.validation_error?` · ${state.validation_error}`:''}`;
  $('ceo-plan-transcript').replaceChildren(...state.messages.map(message=>{const row=document.createElement('article'),title=document.createElement('strong'),body=document.createElement('pre');title.textContent=message.role==='user'?(message.kind==='planning_repair'?'Planning repair feedback':'User'):message.host_compiled_readbacks?.length?'Local CEO · required readback permissions compiled for review':'Local CEO';body.textContent=typeof message.message==='string'?message.message:['question','selection_review'].includes(message.message.status)?message.message.question:JSON.stringify(message.message,null,2);row.append(title,body);if(message.host_compiled_capabilities?.length||message.host_compiled_roots?.length){const caption=document.createElement('p'),controls=document.createElement('pre');caption.textContent='Draft inputs and tools compiled from the CEO selections for your review; execution still requires approval.';controls.textContent=JSON.stringify({input_roots:message.host_compiled_roots??[],capabilities:message.host_compiled_capabilities??[]},null,2);row.append(caption,controls);}return row;}));
 $('ceo-plan-send').disabled=state.status==='generating';$('ceo-plan-abandon').hidden=state.status!=='generating';
}
async function loadCeoSessions(){
 try{const state=await api(`/api/companies/${encodeURIComponent(companyId)}/planning`);$('ceo-plan-sessions').replaceChildren(Object.assign(document.createElement('option'),{value:'',textContent:'Select a saved conversation'}),...state.sessions.map(session=>Object.assign(document.createElement('option'),{value:session.id,textContent:`${session.status} · ${session.id}`})));}catch(e){$('ceo-plan-status').textContent=`Saved planning unavailable: ${e.message}`;}
}
$('ceo-plan-sessions').onchange=async event=>{if(ceoBusy||!event.target.value)return;ceoBusy=true;try{const state=await api(`/api/companies/${encodeURIComponent(companyId)}/planning/${event.target.value}`);ceoSession=state.id;renderCeoSession(state);}catch(e){$('ceo-plan-status').textContent=e.message;}finally{ceoBusy=false;}};
$('ceo-plan-abandon').onclick=async()=>{if(ceoBusy)return;ceoBusy=true;try{const state=await api(`/api/companies/${encodeURIComponent(companyId)}/planning/${ceoSession}`,{method:'POST',body:JSON.stringify({op:'abandon',expected_revision:ceoRevision})});renderCeoSession(state);}catch(e){$('ceo-plan-status').textContent=e.message;}finally{ceoBusy=false;}};
$('ceo-plan-form').onsubmit=async event=>{
 event.preventDefault();if(ceoBusy)return;ceoBusy=true;const button=$('ceo-plan-send');button.disabled=true;
 try{
  clearCeoReview();$('ceo-execution').hidden=true;ceoSession??=crypto.randomUUID();$('ceo-plan-status').textContent='Local CEO is planning…';
  const state=await api(`/api/companies/${encodeURIComponent(companyId)}/planning/${ceoSession}`,{method:'POST',body:JSON.stringify({message:$('ceo-plan-message').value,expected_revision:ceoRevision,...($('ceo-reasoning-only').checked?{planning_mode:'reasoning'}:{}),source_inputs:JSON.parse($('ceo-inputs').value),owned_invocations:JSON.parse($('ceo-owned-invocations').value),...(Object.keys(JSON.parse($('ceo-owned-data').value)).length?{owned_argument_data:JSON.parse($('ceo-owned-data').value)}:{}),...(componentDiscovery.ids().length?{owned_component_ids:componentDiscovery.ids()}:{}),...(ceoRevision===0?{source_files:await prepareSourceFiles($('ceo-source-files').files)}:{}),...($('ceo-separate-duties').checked?{planning_constraints:{separate_source_writers:true}}:{})})});
  $('ceo-source-files').value='';renderCeoSession(state);
  $('ceo-plan-message').value='';button.disabled=state.status==='generating';
 }catch(e){$('ceo-plan-status').textContent=`Planning unavailable: ${e.message}. The company must be connected and registered.`;button.disabled=false;}finally{ceoBusy=false;}
};
function renderObservability(){
 const trace=observability;if(!trace){$('trace-summary').textContent='Select an active or saved run to inspect its harness trace.';for(const id of ['trace-calls','trace-handoffs','trace-issues'])$(id).textContent='No trace loaded.';return;}
 const calls=trace.calls||[],handoffs=trace.context_handoffs||[],issues=trace.issues||[],feedback=trace.feedback_loops||[],classification=trace.assurance?.data_classification?.level||'standard';
 $('trace-summary').innerHTML=`<article><small>CALLS</small><strong>${calls.length}</strong></article><article><small>HANDOFFS</small><strong>${handoffs.length}</strong></article><article><small>ISSUES</small><strong>${issues.length}</strong></article><article><small>REPAIR LOOPS</small><strong>${feedback.length}</strong></article><article><small>DATA</small><strong>${esc(classification)}</strong></article>`;
 $('trace-calls').replaceChildren(...(calls.slice(-18).reverse().map(call=>{const row=document.createElement('p');row.dataset.state=call.state;row.textContent=`${call.agent} / ${call.role} · ${call.model||'system'} · ${call.state}${call.latency_ms!=null?` · ${call.latency_ms} ms`:''}`;return row;})));
 $('trace-handoffs').replaceChildren(...(handoffs.slice(-18).reverse().map(event=>{const row=document.createElement('p');let detail={};try{detail=JSON.parse(event.message);}catch{}row.textContent=`#${event.seq} ${event.agent} · ${event.kind} · ${event.kind==='ceo_stage_accepted'?`stage ${Number(detail.stage)+1} accepted · policy ${detail.policy_revision}`:detail.records??detail.tier??'metadata only'}${detail.tiers?` · ${JSON.stringify(detail.tiers)}`:''}`;return row;})));
 const combined=[...issues.map(event=>({event,type:'issue'})),...feedback.map(event=>({event,type:'feedback'}))].sort((a,b)=>(b.event.seq||0)-(a.event.seq||0));
 $('trace-issues').replaceChildren(...(combined.slice(0,20).map(({event,type})=>{const row=document.createElement('p');row.dataset.state=type;row.textContent=`#${event.seq} ${type.toUpperCase()} · ${event.kind} · ${event.agent}`;return row;})));
 for(const id of ['trace-calls','trace-handoffs','trace-issues'])if(!$(id).children.length)$(id).textContent='None recorded.';
}
ctx.imageSmoothingEnabled=true;
function error(e){if(e?.name==='AbortError')return;$('error').textContent=e.message||String(e);}
const pendingRequests=new Set();
async function api(path,options={}){
 if(publicPreview)throw Error('The public preview cannot reach a live harness.');
 const controller=new AbortController();pendingRequests.add(controller);
 try{
  const headers={'Content-Type':'application/json',...options.headers};if(token)headers.Authorization=`Bearer ${token}`;
  const r=await fetch(base+path,{...options,headers,signal:controller.signal});
  if(r.status===401&&mobileAccessMode)location.replace('/');
  if(!r.ok){const e=new Error(`${r.status}: ${await r.text()}`);e.status=r.status;throw e;}
  return await r.json();
 }finally{pendingRequests.delete(controller);}
}
function renderOrganization(){
 const organization=config?.organization;if(!organization)return;
 document.querySelector('.ops-map > summary span').textContent='Characters, models & memory';
 const lanes=[['Executive oversight',r=>r.tier===-1],['Leadership',r=>r.tier===0],['Governance & delivery',r=>r.tier===1],['Architecture & enablement',r=>r.tier===2],['Engineering & assurance',r=>r.tier>=3]];
 $('org-chart').replaceChildren(...lanes.map(([label,predicate])=>{const lane=document.createElement('div');lane.className='org-tier';const heading=document.createElement('h3');heading.textContent=label;lane.append(heading);for(const role of organization.roles.filter(predicate)){const button=document.createElement('button');button.type='button';button.className='org-card';button.dataset.group=role.group;button.innerHTML=`<strong>${esc(role.title)}</strong><small>${esc(role.scalable?'1..many · ': '')}${esc(role.split?.join(' + ')||role.group)}</small>`;button.onclick=()=>showGent(role.id,true);lane.append(button);}return lane;}));
 const tiers=organization.context?.tiers||[];$('context-flow').replaceChildren(...tiers.map(t=>{const node=document.createElement('div');node.className='context-node';node.innerHTML=`<strong>${esc(t.id)} · ${esc(t.temperature)}</strong><span>${esc(t.meaning)}</span>`;return node;}),Object.assign(document.createElement('div'),{className:'context-dream',textContent:`DREAM · ${organization.execution?.daily_dream_budget_minutes||120} MIN / DAY`}));
}
$('connect').onclick=async()=>{
 try{
  if(working||ceoBusy||localTaskBusy)throw new Error('Finish the active operation before changing connections');clearCeoReview();ceoState=null;ceoSession=null;ceoRevision=0;componentDiscovery.reset();resetOwnedSelection();$('ceo-owned-invocations').value='[]';$('ceo-execution').hidden=true;
  const u=new URL($('base').value);if(u.protocol!=='https:'&&!(u.protocol==='http:'&&['localhost','127.0.0.1','[::1]'].includes(u.hostname)))throw new Error('Use HTTPS for a remote harness.');
  base=u.origin;token=$('token').value.trim();config=await api('/api/config');ownedSelectionPanel.hidden=config.owned_selection_drafts!==true;backendOnline=true;renderOrganization();decorateRoster();$('mcp-connection').textContent='Connected to the configured harness. Its catalog does not grant execution.';
  $('company-controls').hidden=!config.company_mode;
  if(config.company_mode){
   companyId=$('company-id').value.trim();await refreshCompany();if(params.has('onboarding')){navigation.show('building');selectTowerFloor('10');ceoPlanningPanel.hidden=false;await localComputer.check();localComputer.element.scrollIntoView({block:'center'});}$('run').disabled=false;$('run').textContent=config.local_task_router?'Run locally':config.company_tools&&config.local_only?'Plan with the CEO':'Start task';$('task').readOnly=false;$('acceptance-checks').hidden=true;
   if(!$('task').dataset.companyInput){$('task').value='';$('task').placeholder='Describe the goal, relevant details, and what a great result looks like...';$('task').dataset.companyInput='true';}
   $('consent').checked=false;$('consent').disabled=false;$('consent-label').hidden=!!config.local_task_router;$('consent-text').textContent=config.company_tools&&config.local_only?'Discuss requirements with the local CEO; review and approve execution after planning.':'Start the company on this request. The admin judge reviews its web, email, code, model and training actions.';
  }else{$('run').textContent='Start task';$('acceptance-checks').hidden=false;}
  $('company-name').textContent=(companyState?.name||config.company_name||'The Gents Office Co.').toUpperCase();$('status').textContent=`Connected · ${config.auth} · ${config.organization?.roles?.length||config.agents.length} role types`;
  if($('providers'))$('providers').textContent=[...new Set(config.agents.flatMap(a=>[a.planner_provider,a.worker_provider]).concat(config.judges?[config.judges.router_provider,config.judges.completion_provider]:[]).concat(config.catalog_providers||[]))].join(', ');
  if(config.poc){$('task').value=config.poc.task;$('task').readOnly=true;$('dod').value=config.poc.criteria.join('\n');$('dod').readOnly=true;$('required').disabled=true;$('forbidden').disabled=true;$('consent').checked=true;$('consent').disabled=true;$('consent-text').textContent='All inference stays on this Mac; no cloud provider is used.';}
  sprites=config.agents.flatMap((a,i)=>(a.id.toLowerCase()==='cto'?['router']:['planner','worker']).map((role,j)=>({id:a.id,role,color:colors[i%colors.length],x:5.25+i*1.2,y:5.35+j*.85,tx:5.25+i*1.2,ty:5.35+j*.85,waiting:false,index:i,hit:null})));
  const homes=[[1.5,3.8],[3.7,3.7],[1.9,10.8],[4.2,10.5],[3,7.8],[9,10.7]];
  for(const sprite of sprites){const home=homes[sprite.index%homes.length];sprite.x=sprite.tx=home[0]+(sprite.role==='worker'?.6:0);sprite.y=sprite.ty=home[1]+(sprite.role==='worker'?.45:0);}
  if(config.company_mode&&config.company_tools&&!config.judges&&!config.poc)sprites.push({id:'Independent Reviewer',role:'judge',color:'#a9b8ff',x:6,y:6.7,tx:10,ty:9,waiting:false,index:0,hit:null});
  if(config.company_mode||config.judges||config.poc){if(!sprites.some(s=>s.id.toLowerCase()==='cto'))sprites.push({id:'CTO',role:'router',color:'#8cbaef',x:6,y:5.3,tx:5,ty:2,waiting:false,index:0,hit:null});}
  if(config.judges||config.poc)sprites.push({id:'Compliance Security & QA Engineer',role:'judge',color:'#a9b8ff',x:6,y:6.7,tx:10,ty:9,waiting:false,index:0,hit:null});
  if(config.company_mode)for(const [id,role,x,y,color,index] of [['Admin Judge','admin',9,9,'#b59bd8',6],['Operations Gent','tool',6,6,'#74a49c',7],['Training Gent','training',10.6,3.6,'#bd95c6',8],['CEO','oversight',2,2,'#d5a85e',9],['CFO','finance',2,2,'#d4b577',10],['Research Gent','research',2,2,'#92bd9c',11]])sprites.push({id,role,x,y,tx:x,ty:y,color,index,waiting:false});
  assignCrewLooks();refreshOfficeTelemetry();updateDashboardControls();$('run').disabled=false;
  $('agents').replaceChildren(...[...config.agents.map((a,i)=>[a.id,colors[i%colors.length]]),...(config.judges||config.poc?[["CTO",'#ffdf87'],["Compliance Security & QA Engineer",'#a9b8ff']]:[])].map(([id,color])=>{const d=document.createElement('button');d.type='button';d.className='badge';d.dataset.agent=id;d.style.borderColor=color;d.textContent=`${gentName(id)} · open dossier`;d.onclick=()=>showGent(id,true);return d;}));
  $('error').textContent='';if(!tourMode){await refreshHistory();updateJobBoard();const previous=localStorage.getItem(runKey());if(previous&&!working){try{const saved=await api(`/api/runs/${previous}`);await openRun(previous,saved);}catch(e){if(e.status===404)localStorage.removeItem(runKey());else throw e;}}await followLatestRun();await refreshAttention();}updateSignal();
 }catch(e){if(e?.name==='AbortError')return;error(e);updateSignal();}
};
$('token').onchange=()=>{clearCeoReview();ceoState=null;ceoSession=null;ceoRevision=0;componentDiscovery.reset();resetOwnedSelection();$('ceo-owned-invocations').value='[]';$('ceo-inputs').value='[]';$('ceo-bindings').value='[]';$('ceo-plan-transcript').replaceChildren();$('ceo-execution').hidden=true;token=$('token').value.trim();};
$('logout').onclick=()=>{if(ceoBusy)return;clearCeoReview();ceoState=null;ceoSession=null;ceoRevision=0;componentDiscovery.reset();resetOwnedSelection();$('ceo-owned-invocations').value='[]';$('ceo-execution').hidden=true;for(const request of pendingRequests)request.abort();finish();token='';$('token').value='';localStorage.removeItem(runKey());events=[];seen=0;runId=null;pending=null;$('history').replaceChildren();$('judgement').textContent='';for(const id of ['task','dod','required','forbidden'])$(id).value='';render();$('status').textContent='Signed out';};
$('login').onclick=async()=>{try{if(working||ceoBusy)throw new Error('Finish the active operation before switching sign-in');if(!window.__TAURI__)throw new Error('Use the macOS Tauri app for native sign-in; see the auth chapter.');token=await window.__TAURI__.core.invoke('login',{tenant:$('tenant').value.trim(),clientId:$('client').value.trim(),apiId:$('api').value.trim()});$('token').value='';$('status').textContent='Signed in · access token kept in memory';}catch(e){if(e?.name==='AbortError')return;error(e);}};
function showTaskSummary(title,text,{answer='',building=false}={}){
 $('task-summary').hidden=false;$('task-route').textContent=title;
 if($('task-summary-text').textContent!==text)$('task-summary-text').textContent=text;
 const rendered=safeAnswer(answer);if($('direct-answer').textContent!==rendered)$('direct-answer').textContent=rendered;$('direct-answer').hidden=!rendered;
 $('go-building').hidden=!building;
}
function offerPlan(prompt,criteria,reason='Review a local team plan before any work is authorized.'){
 if(!$('task').value.trim())throw Error('Describe the task for the CEO');
 $('ceo-plan-new').click();$('ceo-plan-message').value=[prompt,criteria.length?'Definition of done:\n'+criteria.join('\n'):''].filter(Boolean).join('\n\n').slice(0,4000);
 nextBuildingFloor='10';showTaskSummary('Local team · plan required',reason,{building:true});
}
$('go-building').onclick=()=>{
 navigation.show('building');if(nextBuildingFloor){selectTowerFloor(nextBuildingFloor);if(!ceoPlanningPanel.hidden){ceoPlanningPanel.scrollIntoView({block:'start'});$('ceo-plan-message').focus({preventScroll:true});}nextBuildingFloor=null;}
};
function finishLocalTask(){localTaskBusy=false;localTaskId=null;clearTimeout(localTaskPoll);$('run').disabled=false;$('cancel').disabled=true;updateSignal();}
function applyLocalTask(data,prompt,criteria){
 if(data.status==='requires_plan'){finishLocalTask();offerPlan(prompt,criteria,data.reason);return;}
 if(data.status==='running'||data.status==='stopping'){
  localTaskId=data.id||localTaskId;if(!localTaskId)throw Error('The harness did not return a task ID');
  $('cancel').disabled=data.status==='stopping';
  showTaskSummary('Direct · local',data.summary||'Waiting for the local model.');
  clearTimeout(localTaskPoll);localTaskPoll=setTimeout(async()=>{try{if(localTaskId)applyLocalTask(await api(`/api/local/tasks/${encodeURIComponent(localTaskId)}`),prompt,criteria);}catch(e){finishLocalTask();error(e);}},850);return;
 }
 finishLocalTask();const done=data.status==='done';
 showTaskSummary(done?(data.cached?'Direct · cached answer':'Direct · local answer'):'Direct · '+String(data.status||'unavailable'),data.summary||data.reason||(done?'Finished locally.':'The local model did not return an answer.'),{answer:done?data.answer:''});
}
$('run').onclick=async()=>{
 if(working||ceoBusy||localTaskBusy||publicPreview)return;
 try{
  if(!config)throw new Error('Connect to your Mac before submitting a prompt.');
  const requested=$('task').value.trim(),requestedCriteria=lines('dod');
  if(config.local_task_router){
   if(!requested)throw Error('Enter a prompt');
   localTaskBusy=true;nextBuildingFloor=null;$('run').disabled=true;$('cancel').disabled=true;$('error').textContent='';
   showTaskSummary('Local routing','Checking model capacity and the task requirements.');updateSignal();
   try{applyLocalTask(await api('/api/local/tasks',{method:'POST',body:JSON.stringify({prompt:requested,definition_of_done:requestedCriteria})}),requested,requestedCriteria);}catch(e){finishLocalTask();error(e);}
   return;
  }
  if(config.company_mode&&config.company_tools&&config.local_only){offerPlan(requested,requestedCriteria);return;}
  working=true;$('run').disabled=true;$('cancel').disabled=true;$('error').textContent='';
  let criteria=lines('dod');
  const task=$('task').value.trim();
  if(config.company_mode&&criteria.length===0)criteria=['Deliver a useful, complete response to the requested task','State assumptions, evidence limits, and unresolved questions clearly'];
  let payload={task,consent:$('consent').checked,definition_of_done:criteria,acceptance_checks:{required_substrings:lines('required'),forbidden_substrings:lines('forbidden')}};
  const signature=JSON.stringify(payload);
  if(config.company_mode){
   if(!$('consent').checked)throw new Error('Review the request and check the authorization box before asking the Gents');
   if(!task)throw new Error('Describe the task you want the Gents to complete');
   if(new TextEncoder().encode(task).length>10000)throw new Error('Task must be at most 10,000 UTF-8 bytes');
   if(!pending||pending.signature!==signature){
    const scopedRun=crypto.randomUUID();
    const intake={idea:task,acceptance:criteria.join('\n'),deliverable_type:config.company_tools?'agent':'text',exclusions:'Unrequested paid services, credential disclosure, cross-company data access, destructive host actions without exact confirmation',timeline:'Continue across checkpoints until done or cancelled; 30-day session safety limit',company_signer:'Local operator browser approval',provider_signer:'Gents company',questions:'None supplied',budget_usd:0,signature_status:'unsigned'};
    const state=await api(`/api/companies/${encodeURIComponent(companyId)}`,{method:'POST',body:JSON.stringify({op:'intake',run_id:scopedRun,intake})});
    const job=state.jobs.find(item=>item.run_id===scopedRun);if(!job)throw new Error('The frozen company intake was not returned');
    await api(`/api/companies/${encodeURIComponent(companyId)}`,{method:'POST',body:JSON.stringify({op:'approve',run_id:scopedRun,digest:job.digest})});
    payload={...payload,company_id:companyId,run_id:scopedRun,consent:false,acceptance_checks:{required_substrings:[],forbidden_substrings:[]}};
    pending={signature,body:JSON.stringify(payload),key:crypto.randomUUID()};
   }
  }else{
   const body=JSON.stringify(payload);if(!pending||pending.body!==body)pending={body,key:crypto.randomUUID()};
  }
  const body=pending.body;
  const r=await api('/api/runs',{method:'POST',headers:{'Idempotency-Key':pending.key},body});
  pending=null;events=[];seen=0;runStarted=Date.now();runStatus='running';$('judgement').textContent='';render();runId=r.id;
  localStorage.setItem(runKey(),runId);$('cancel').disabled=false;
  $('status').textContent='Run admitted';$('run-info').textContent=`Run ${runId} · starting`;updateSignal();poll=setTimeout(tick,100);refreshHistory().catch(error);
 }catch(e){if(e?.name==='AbortError')return;if([400,409,413].includes(e.status))pending=null;error(e);finish();}
};
async function refreshHistory(){
 const result=await api('/api/runs');
 runHistory=result.runs.filter(r=>!config?.company_mode||r.company_id===companyId);
 $('history').replaceChildren(...runHistory.map(r=>{const o=document.createElement('option');o.value=r.id;o.textContent=`${new Date(r.created_at_ms).toLocaleString()} · ${r.status}${r.task?` · ${r.task.slice(0,38)}`:''}`;return o;}));
 if(runId)$('history').value=runId;
 updateGentPanel();updateJobBoard();
}
async function openRun(id,saved=null){
 if(working)throw new Error('Cancel or finish the active view before opening another run');
 const r=saved||await api(`/api/runs/${id}`);if(config?.company_mode&&r.company_id!==companyId)throw new Error('Switch to the matching company before opening this run');runId=id;runStatus=r.status;events=r.events;seen=0;applyEvents();render();localStorage.setItem(runKey(),id);
 $('status').textContent=`Run ${r.status}`;
 runStarted=r.events[0]?.timestamp_ms||Date.now();$('run-info').textContent=`Run ${runId} · ${r.status}`;if(r.status==='running'){working=true;$('run').disabled=true;$('cancel').disabled=false;poll=setTimeout(tick,100);}
}
$('resume').onclick=async()=>{try{const id=$('history').value;if(id){await openRun(id);followCompany=false;}}catch(e){if(e?.name==='AbortError')return;error(e);}};
$('delete-run').onclick=async()=>{try{const id=$('history').value;if(!id)return;await api(`/api/runs/${id}`,{method:'DELETE'});if(id===localStorage.getItem(runKey()))localStorage.removeItem(runKey());if(id===runId){events=[];seen=0;runId=null;render();}await refreshHistory();}catch(e){if(e?.name==='AbortError')return;error(e);}};
const esc=value=>String(value??'').replace(/[&<>'"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;',"'":'&#39;','"':'&quot;'}[c]));
const canonicalAgent=id=>id==='Independent Reviewer'?'Compliance Security & QA Engineer':id==='Routing Judge'||id==='cto'?'CTO':id==='Completion Judge'||id==='compliance-security-qa'?'Compliance Security & QA Engineer':id;
const orgRole=id=>config?.organization?.roles?.find(role=>role.id===positionKey(id));
const gentName=id=>{if(id==='Independent Reviewer')return id;const canonical=canonicalAgent(id);if(canonical==='CTO')return config?.organization?.roles?.find(r=>r.id==='cto')?.title||'CTO';if(canonical==='Compliance Security & QA Engineer')return config?.organization?.roles?.find(r=>r.id==='compliance-security-qa')?.title||canonical;return orgRole(id)?.title||canonical;};
const sameAgent=(left,right)=>canonicalAgent(left)===canonicalAgent(right)||positionKey(left)===positionKey(right);
const friendlyKind=kind=>({workspace_ready:'Job opened',onboarding_started:'Onboarding',onboarding_completed:'Onboarding complete',route_accepted:'Team assigned',plan_accepted:'Planning together',working:'Building',testing:'Independent review',completion_review:'Completion review',sleep_started:'Dream cycle',dream_completed:'Memory cached',completed:'Job completed',blocked:'Job blocked',failed:'Job failed'}[kind]||kind?.replaceAll('_',' ')||'Available');
function currentRoute(){const event=[...events].reverse().find(e=>e.kind==='route_accepted');if(!event)return null;try{return JSON.parse(event.message);}catch{return null;}}
function usageFor(id){
 const calls=events.filter(e=>sameAgent(e.agent,id)&&e.reply),roles={planner:0,worker:0,router:0,judge:0,dreamer:0};let estimated=false;
 for(const e of calls){const u=e.reply.usage||{},known=(u.input??0)+(u.output??0);const tokens=known||Math.ceil((e.reply.text||'').length/4);if(!known)estimated=true;const role=activityRole(e.role);roles[role]=(roles[role]||0)+tokens;}
 const total=Object.values(roles).reduce((a,b)=>a+b,0);return {calls:calls.length,roles,total,estimated};
}
function gentProfile(id){
 if(id==='Training Gent'){const job=companyState?.training?.[0];return {id,name:`Training Gent · ${job?.manifest?.role||'role specialization'}`,specialty:'Offline LoRA training with reviewed examples, held-out evaluation and immutable base weights.',assignment:job?.manifest?.base_model||'Waiting for a dataset',latest:{kind:job?.progress?.phase||job?.state||'available'},usage:{total:0,calls:0,estimated:false},plannerPct:0,workerPct:0,plannerModel:'See Training Room metrics',workerModel:'MLX LoRA',publicEvents:[],route:null,isRouter:false,isJudge:false};}
 const agent=config?.agents?.find(a=>sameAgent(a.id,id)),role=orgRole(id),route=currentRoute(),assignment=route?.deployments?.find(x=>sameAgent(x.agent_id,id))||route?.assignments?.find(x=>sameAgent(x.agent,id));
 const latest=[...events].reverse().find(e=>sameAgent(e.agent,id)),usage=usageFor(id),workTotal=usage.roles.planner+usage.roles.worker;
 const plannerPct=workTotal?Math.round(usage.roles.planner/workTotal*100):0,workerPct=workTotal?100-plannerPct:0;
 const canonical=canonicalAgent(id),isRouter=canonical==='CTO',isJudge=canonical==='Compliance Security & QA Engineer';
 const specialty=role?.responsibility||(isRouter?'Owns staffing, routing, access, and production authorization':isJudge?'Independent compliance, security, accessibility, and quality evidence gate':agent?.specialty||agent?.assignment||(id.includes('Builder')?'Business software implementation':'Independent quality verification'));
 const configuredModel=config?.organization?.models?.find(m=>m.key===role?.model)?.display;
 const plannerModel=agent?.planner_model||configuredModel||config?.poc?.planner_model||config?.judges?.router_model||'Configured planner';
 const workerModel=agent?.worker_model||configuredModel||config?.poc?.worker_model||config?.judges?.completion_model||'Configured worker';
 const publicEvents=events.filter(e=>sameAgent(e.agent,id)&&['route_accepted','plan_accepted','agent_completed','completion_review','tool_result','dream_completed','onboarding_completed','coordination_candidate_submitted','coordination_independent_review'].includes(e.kind)).slice(-12).reverse();
 return {id,name:role?.title||gentName(id),specialty,assignment:assignment?.responsibility||assignment?.assignment||agent?.specialty||agent?.assignment||(role?.scalable?'Available to be staffed by the CTO and PM':'Standing by'),latest,usage,plannerPct,workerPct,plannerModel,workerModel,publicEvents,route,isRouter,isJudge};
}
function updateJobBoard(){
 const latest=events.at(-1),current=runHistory.find(r=>r.id===runId);$('current-job').textContent=current?.task||$('task').value.trim()||'No active job';
 $('mobile-task-text').textContent=$('current-job').textContent;
 $('current-process').textContent=latest?`${gentName(latest.agent)} · ${friendlyKind(latest.kind)}`:(config?'Gents assembled · awaiting job':'Connect to assemble the Gents');
}
let activeGentPhase=null;
function showGent(id,pinned=false,phase=null){const changed=activeGent!==id||activeGentPhase!==phase;activeGent=id;activeGentPhase=phase;if(pinned){drawerPinned=true;clearHover();}$('gent-drawer').hidden=false;updateGentPanel();if(changed)$('gent-drawer').scrollTop=0;}
function hideGent(){if(drawerPinned)return;activeGent=null;$('gent-drawer').hidden=true;}
function updateGentPanel(){
 assignCrewLooks();
 if(config)decorateRoster();
 if(!activeGent)return;const p=gentProfile(activeGent),history=runHistory.slice(0,20),assigned=p.route?(p.route.deployments||p.route.assignments||[]):[];
 const wardrobeOpen=$('gent-profile').querySelector('.gent-wardrobe')?.open,scrollTop=$('gent-drawer').scrollTop;
 const assignmentList=p.isRouter&&assigned.length?`<div class="dossier-section"><h4>First task assignments</h4><ul>${assigned.map(a=>`<li><strong>${esc(gentName(a.agent_id||a.agent))}</strong> — ${esc(a.responsibility||a.assignment||'Assigned')}</li>`).join('')}</ul></div>`:'';
 const rationale=p.publicEvents.length?p.publicEvents.map(e=>`<li><strong>${esc(friendlyKind(e.kind))}</strong></li>`).join(''):'<li>No public decisions recorded yet.</li>';
 const jobs=history.length?history.map(r=>`<li>${esc(new Date(r.created_at_ms).toLocaleString())} · <strong>${esc(r.status)}</strong><br>${esc(r.task||'Legacy saved job')}</li>`).join(''):'<li>No previous jobs yet.</li>';
 $('gent-profile').innerHTML=`<span class="dossier-kicker">GENT DOSSIER / LIVE</span><h3>${esc(p.name)}</h3><p class="gent-specialty">${esc(p.specialty)}</p><span class="gent-state">${esc(friendlyKind(p.latest?.kind))}</span><div class="stat-grid"><div class="stat-card"><small>TOKENS</small><strong>${Number(p.usage.total||0).toLocaleString()}${p.usage.estimated?' est.':''}</strong></div><div class="stat-card"><small>MODEL CALLS</small><strong>${p.usage.calls}</strong></div></div><div class="dossier-section"><h4>Current assignment</h4><p>${esc(p.assignment)}</p></div><div class="dossier-section"><h4>Planner / worker activity</h4><div class="role-meter"><div><span>Planner · ${p.plannerPct}%</span><span>${esc(p.plannerModel)}</span></div><span class="meter-track"><span class="meter-fill" style="width:${p.plannerPct}%"></span></span></div><div class="role-meter"><div><span>Worker · ${p.workerPct}%</span><span>${esc(p.workerModel)}</span></div><span class="meter-track"><span class="meter-fill" style="width:${p.workerPct}%"></span></span></div></div>${assignmentList}<div class="dossier-section"><h4>Public decisions & evidence</h4><ul>${rationale}</ul><p class="privacy-note">Observable rationale, plans, actions, and evidence are shown. Private chain-of-thought is not recorded or exposed.</p></div><div class="dossier-section"><h4>Current & previous jobs</h4><ul>${jobs}</ul></div>`;
 const model=modelForGent(activeGent,activeGentPhase),character=characterFor(activeGent,activeGentPhase),key=character.appearanceKey;
 $('gent-profile').insertAdjacentHTML('afterbegin',`<figure class="gent-portrait" data-position="${esc(key)}" data-model="${esc(modelKey(model))}" data-character="${character.id}" style="--gent-accent:${character.accent}"><img src="${character.src}" alt="${esc(character.name)} in a suit — ${esc(gentName(activeGent))}"><figcaption><strong>${esc(character.name)}</strong><span>${esc(activeGentPhase||'Position')} · ${esc(model)}</span></figcaption></figure>`);
 const wardrobe=document.createElement('details');wardrobe.className='gent-wardrobe';
 const summary=document.createElement('summary');summary.textContent=`Choose this position’s character${activeGentPhase?` · ${activeGentPhase}`:''}`;wardrobe.append(summary);
 const choices=document.createElement('div');choices.className='character-choices';choices.setAttribute('aria-label','Position character appearances');
 for(const look of characters){const button=document.createElement('button');button.type='button';button.className='character-choice';const owner=[...crewLooks].find(([ownerKey,value])=>value?.id===look.id&&ownerKey!==key);button.disabled=!!owner;button.title=owner?`${look.name} is already assigned to ${owner[0]}`:look.name;button.setAttribute('aria-label',look.name);button.setAttribute('aria-pressed',String(look.id===character.id));const img=document.createElement('img');img.src=look.src;img.alt='';button.append(img);button.onclick=()=>{avatarChoices[key]=look.id;try{localStorage.setItem('gents:unique-crew:v2',JSON.stringify(avatarChoices));}catch{}updateGentPanel();$('gent-profile').querySelector('.gent-wardrobe').open=true;};choices.append(button);}
 const note=document.createElement('p');note.className='wardrobe-note';note.textContent='One identity per Gent. Assigned faces are unavailable to prevent duplicates.';wardrobe.append(note);
 wardrobe.open=!!wardrobeOpen;wardrobe.append(choices);$('gent-profile').querySelector('.gent-portrait').after(wardrobe);$('gent-drawer').scrollTop=scrollTop;
}
function modelForGent(id,phase=null){
 const latest=[...events].reverse().find(e=>sameAgent(e.agent,id)&&e.model&&(!phase||activityRole(e.role)===phase||phase==='worker'&&activityRole(e.role)==='judge'));
 if(latest)return latest.model.replace(/^(local|mlx|mock)\s*\/\s*/i,'');
 if(id==='Independent Reviewer')return 'Selected in the frozen task review';
 if(id==='Admin Judge')return config?.admin_judge||'Qwen3-8B';
 if(id==='Operations Gent')return 'Operations coordinator';
 if(id==='Training Gent')return companyState?.training?.[0]?.manifest?.base_model||'Training worker';
 const agent=config?.agents?.find(a=>sameAgent(a.id,id));
 return agent?.[`${phase||'worker'}_model`]||config?.organization?.models?.find(m=>m.key===orgRole(id)?.model)?.display||(id==='CEO'?'Qwen3-8B':'Unassigned');
}
function decorateRoster(){
 for(const button of $('org-chart').querySelectorAll('.org-card')){
  const role=config?.organization?.roles?.find(r=>r.title===button.querySelector('strong')?.textContent),look=characterFor(role?.id);
  if(button.dataset.character===look.id)continue;
  button.querySelector('.roster-portrait')?.remove();const img=document.createElement('img');img.className='roster-portrait';img.src=look.src;img.alt='';img.loading='lazy';img.decoding='async';button.prepend(img);button.dataset.character=look.id;button.dataset.position=look.position;button.style.setProperty('--gent-accent',look.accent);
 }
}
$('close-gent').onclick=()=>{drawerPinned=false;activeGent=null;activeGentPhase=null;clearHover();$('gent-drawer').hidden=true;};
function applyEvents(){for(const e of events.slice(seen)){if(e.kind==='round_started')$('judgement').textContent=e.message;if(e.kind==='completion_review'){try{const v=JSON.parse(e.message);$('judgement').textContent=`Review: ${v.verdict}${Number.isFinite(v.criteria_score_percent)?` · ${v.criteria_score_percent}% on submitted criteria`:''}`;}catch{}}if(e.kind==='workspace_ready'){try{$('artifact').textContent=`Artifact: ${JSON.parse(e.message).artifact}`;}catch{}}if(e.kind==='route_accepted'){const route=JSON.parse(e.message);const assigned=route.deployments||route.assignments||[];document.querySelectorAll('.badge').forEach(b=>{const d=assigned.find(x=>sameAgent(x.agent_id||x.agent,b.dataset.agent));b.textContent=d?`${gentName(d.agent_id||d.agent)} · assigned`:`${gentName(b.dataset.agent)} · open dossier`;b.style.opacity=d?'1':'.68';});for(const d of assigned){for(const sprite of sprites.filter(s=>sameAgent(s.id,d.agent_id||d.agent))){sprite.tx=3+sprite.index*.45+(sprite.role==='worker'?.25:-.25);sprite.ty=3+(sprite.role==='worker'?.38:-.3);}}}const phase=activityRole(e.role),together=['planner','onboarding'].includes(phase),targets=phase==='dreamer'||together?sprites.filter(s=>sameAgent(s.id,e.agent)):sprites.filter(s=>sameAgent(s.id,e.agent)&&s.role===phase);for(const sprite of targets){const [x,y]=rooms[e.room]||rooms.done;sprite.tx=x+sprite.index*.38+(sprite.role==='worker'?.25:-.25);sprite.ty=y+(sprite.role==='worker'?.42:-.32);sprite.waiting=['call_started','loading','sleep_started'].includes(e.kind);}}seen=events.length;updateJobBoard();updateGentPanel();}
async function tick(){try{const [r,trace]=await Promise.all([api(`/api/runs/${runId}`),api(`/api/runs/${runId}/observability`).catch(()=>observability)]);backendOnline=true;$('error').textContent='';runStatus=r.status;events=r.events;observability=trace;applyEvents();render();renderObservability();await refreshAttention();const elapsed=Math.max(0,Math.round((Date.now()-runStarted)/1000)),latest=events.at(-1);$('status').textContent=`Run ${r.status}${latest?` · ${latest.kind}`:''}`;$('run-info').textContent=`Run ${runId} · ${r.status} · ${elapsed}s${latest?.model?` · ${latest.agent}/${latest.role} · ${latest.model}`:''}`;if(r.status==='running')poll=setTimeout(tick,1500);else{finish();await refreshHistory();}updateSignal();}catch(e){if(e?.name==='AbortError')return;backendOnline=false;error(e);updateSignal();poll=setTimeout(tick,3000);}}
function finish(){working=false;clearTimeout(poll);$('run').disabled=false;$('cancel').disabled=true;}
$('cancel').onclick=async()=>{try{if(localTaskId){await api(`/api/local/tasks/${encodeURIComponent(localTaskId)}/cancel`,{method:'POST'});$('cancel').disabled=true;showTaskSummary('Direct · local','Stop requested.');return;}await api(`/api/runs/${runId}/cancel`,{method:'POST'});$('status').textContent=config?.poc?'Cancel requested · owned local work will stop':'Cancel requested · active call may finish and be billed';}catch(e){if(e?.name==='AbortError')return;error(e);}};
const n=x=>x===null||x===undefined?'unknown':x;
const activityRows=()=>events.slice(-80).reverse().map(e=>({seq:e.seq,timestamp_ms:e.timestamp_ms,agent:e.agent,role:e.role,kind:e.kind,model:e.model??null}));
function render(){
 updateSignal();updateSpriteActivity();
 const rows=activityRows();
 const summary=e=>`${new Date(e.timestamp_ms).toLocaleTimeString()} · ${gentName(e.agent)} · ${friendlyKind(e.kind)}`;
 $('break-room-log').textContent=rows.map(summary).join('\n')||'No recorded activity.';
 const replies=events.filter(e=>e.reply),completed=new Set(replies.map(e=>e.call_id).filter(Boolean)),unresolved=events.filter(e=>e.kind==='call_started'&&e.call_id&&!completed.has(e.call_id)).length;
 $('totals').textContent=`${replies.length} completed model calls · ${unresolved} unfinished`;
 $('events').replaceChildren(...rows.map(e=>{const d=document.createElement('p');d.className='event';d.textContent=summary(e);return d;}));
 if(runStatus&&!localTaskBusy){const stage=taskMilestone({events,working,status:runStatus,research:officeTelemetry.research});const final=runStatus==='completed'&&events.findLast(e=>e.kind==='completed')?.message||'';
  showTaskSummary(`Task · ${stage.label}`,stage.detail,{answer:final,building:working||runStatus==='running'});
 }
}
async function refreshCompany(){
 companyState=await api(`/api/companies/${encodeURIComponent(companyId)}`,{method:'POST',body:JSON.stringify({op:'status'})});
 $('company-name').textContent=companyState.name;
 $('company-context').textContent=companyState.tiers.map(t=>`${t.tier}: ${t.records}`).join(' · ')||'No context records yet';
 renderLearning();
 $('capability-status').textContent=config?.company_tools?`Admin judge: ${config.admin_judge||'configured local model'} · ${Object.keys(config.tools||{}).length} tools available`:'Company observation mode';
}
let lastMeeting=null,companyPollBusy=false;
function renderLearning(){
 $('learning-operations').hidden=!config?.company_mode;
 const jobs=companyState?.training||[];
 $('training-status').innerHTML=jobs.length?jobs.slice(0,4).map(job=>{const m=job.progress?.metrics||{},phase=['candidate','active','retired','failed','cancelled'].includes(job.state)?job.state:(job.progress?.phase||job.state);return `<article class="training-job"><strong>${esc(job.manifest.role)} · ${esc(phase)}</strong><span>${esc(job.manifest.base_model)}</span><small>${esc(job.id)}</small><p>${job.manifest.smoke?'Synthetic smoke test · promotion disabled':`Reviewed role dataset · ${esc(job.manifest.iterations)} iterations`}</p>${m.baseline_test_loss!==undefined?`<p>Held-out loss ${Number(m.baseline_test_loss).toFixed(4)} → ${Number(m.adapter_test_loss).toFixed(4)} · ${Number(m.peak_memory_gb).toFixed(1)} GB peak</p>`:m.iteration!==undefined?`<p>Iteration ${esc(m.iteration)} · training loss ${esc(m.train_loss)}</p>`:''}<small>Training and inference share one GPU queue.</small></article>`;}).join(''):'<p>No training jobs. Prepare reviewed examples through the CLI.</p>';
 const running=companyState?.jobs?.filter(j=>j.state==='running')||[],overdue=(companyState?.milestones||[]).filter(m=>m.state!=='done'&&m.due_ms&&m.due_ms<Date.now());
 $('ceo-status').textContent=`CEO observes active work every 30 seconds; model reviews follow progress or risk. ${running.length} active jobs · ${overdue.length} overdue milestones. Unknown deadlines remain unknown.`;
 const meeting=companyState?.meetings?.[0];$('meeting-brief').textContent=meeting?.brief||'No all-hands meeting called.';
 if(!sprites.some(s=>s.id==='CEO'))sprites.push({id:'CEO',role:'oversight',color:'#f0ca75',x:2,y:2,tx:2,ty:2,index:0,waiting:false,roamAt:Infinity});
 if(jobs.length&&!sprites.some(s=>s.id==='Training Gent'))sprites.push({id:'Training Gent',role:'training',color:'#c4b2ed',x:10.3,y:3.1,tx:10.3,ty:3.1,index:1,waiting:false,roamAt:Infinity});
 const trainee=sprites.find(s=>s.id==='Training Gent');if(trainee){trainee.waiting=jobs.some(j=>j.state==='queued'&&j.progress?.phase&&j.progress.phase!=='candidate');trainee.tx=10.3;trainee.ty=3.1;}
 if(meeting&&meeting.id!==lastMeeting){lastMeeting=meeting.id;conferenceUntil=Number.isFinite(meeting.created_at_ms)?Math.max(0,meeting.created_at_ms+15000):0;for(const [i,s] of sprites.filter(s=>s.role!=='training').entries()){s.tx=1.7+(i%5)*.55;s.ty=8.5+Math.floor(i/5)*.7;s.roamAt=performance.now()+15000;}}
}
async function followLatestRun(){
 if(!config?.company_mode||!followCompany||working)return;
 const latest=runHistory.find(r=>r.status==='running')||runHistory[0];
 if(latest&&latest.id!==runId)await openRun(latest.id);
}
async function syncCompanyView(){
 if(tourMode||!config?.company_mode||companyPollBusy)return;companyPollBusy=true;
 try{await refreshCompany();await refreshHistory();await followLatestRun();await refreshAttention();backendOnline=true;updateSignal();}
 catch{backendOnline=false;updateSignal();}finally{companyPollBusy=false;}
}
setInterval(syncCompanyView,5000);
document.addEventListener('visibilitychange',()=>{if(!document.hidden){syncCompanyView();if(working){clearTimeout(poll);tick();}}});
window.addEventListener('online',()=>{syncCompanyView();if(working){clearTimeout(poll);tick();}});
$('watch-company').onclick=async()=>{try{if(working||ceoBusy)throw new Error('Finish the active operation before changing company');clearCeoReview();ceoState=null;ceoSession=null;ceoRevision=0;componentDiscovery.reset();resetOwnedSelection();$('ceo-owned-invocations').value='[]';$('ceo-execution').hidden=true;followCompany=true;conferenceUntil=0;companyId=$('company-id').value.trim();events=[];seen=0;runId=null;activeGent=null;$('gent-drawer').hidden=true;render();await refreshCompany();await refreshHistory();await followLatestRun();}catch(e){error(e);}};
$('export').onclick=()=>{const url=URL.createObjectURL(new Blob([JSON.stringify({runId,activity:activityRows()},null,2)],{type:'application/json'}));const a=document.createElement('a');a.href=url;a.download='gents-events.json';a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);};
$('focus-request').onclick=()=>{navigation.show('prompt');$('task').focus();};
$('jump-connection').onclick=()=>{navigation.show('prompt');$('request-desk').querySelector('.connection-settings').open=true;$('base').focus();};
$('inspect-mcp').onclick=()=>{mcpFloor.hidden=!mcpFloor.hidden;if(!mcpFloor.hidden){if(config){loadMcpCatalog();componentDiscovery.load();}else $('mcp-state').textContent='Catalog unavailable without a connected local harness.';mcpFloor.scrollIntoView({block:'start'});}};
$('office-zoom').oninput=()=>{clearHover();canvas.style.width=`${$('office-zoom').value}%`;$('office-zoom-value').textContent=`${$('office-zoom').value}%`;};
$('mobile-disconnect').onclick=async()=>{try{const response=await fetch('/mobile/session',{method:'DELETE'});if(response.ok)location.reload();else throw new Error('Could not disconnect this phone');}catch(e){error(e);}};
async function mobileStatus(){
 if(publicPreview||['localhost','127.0.0.1','[::1]'].includes(location.hostname))return;
 try{const response=await fetch('/mobile/status');if(!response.ok)return;const status=await response.json();if(status.execution==='laptop'){mobileAccessMode=true;$('mobile-access').hidden=false;$('base').readOnly=true;$('mobile-computer').textContent=`Running on ${status.computer}. This phone is a control panel; closing it does not stop work.`;}}catch{}
}
$('restart-company').onclick=async()=>{try{await api('/api/company/restart',{method:'POST',body:'{}'});backendOnline=false;updateSignal();}catch(e){$('attention-error').textContent=e.message;}};
async function refreshAttention(){
 if(tourMode||!config?.company_tools)return;
 const ids=[...new Set([working?runId:null,...(companyState?.jobs||[]).filter(j=>j.state==='running').map(j=>j.run_id)].filter(Boolean))];
 attention=null;attentionRun=null;
 for(const id of ids){try{const state=await api(`/api/runs/${id}/attention`);if(state.attention&&!state.attention.answer){attention=state.attention;attentionRun=id;break;}}catch(e){if(e.status!==404)throw e;}}
 $('attention-panel').hidden=!attention;
 if(attention)$('attention-question').textContent=attention.question;
}
$('attention-form').onsubmit=async e=>{
 e.preventDefault();if(!attentionRun||!attention)return;
 const button=e.currentTarget.querySelector('button');button.disabled=true;
 try{await api(`/api/runs/${attentionRun}/attention`,{method:'POST',body:JSON.stringify({question_id:attention.id,answer:$('attention-answer').value})});$('attention-answer').value='';$('attention-error').textContent='';attention=null;await refreshAttention();updateSignal();}
 catch(e){$('attention-error').textContent=e.message;}finally{button.disabled=false;}
};
function updateSignal(){
 const active=(companyState?.jobs||[]).some(j=>j.state==='running')||working||localTaskBusy;
 const training=(companyState?.training||[]).some(j=>['running','queued'].includes(j.state));
 const state=attention?'yellow':active||training?'green':'red';
 $('company-signal').dataset.state=state;
 $('signal-title').textContent=publicPreview?'DEMO':attention?'QUESTION':active||training?'WORKING':config&&backendOnline?'CONNECTED':'OFFLINE';
 $('signal-detail').textContent=publicPreview?'Preview only':attention?'Operator input needed':config&&!backendOnline?'Reconnecting to the Mac…':active||training?'Work in progress':'Ready for the next task';
}
function updateSpriteActivity(){
 const resolved=new Set(events.filter(e=>e.reply).map(e=>e.call_id));
 for(const sprite of sprites){
  const matching=events.filter(e=>sameAgent(e.agent,sprite.id)&&(activityRole(e.role)===sprite.role||sprite.role==='worker'&&activityRole(e.role)==='judge'||['Operations Gent','Training Gent','CEO'].includes(sprite.id)));
  const latest=matching.at(-1);
  sprite.busy=backendOnline&&working&&!attention&&!!latest&&(['loading','tool_started','context_retrieved'].includes(latest.kind)||latest.kind==='call_started'&&!resolved.has(latest.call_id));
  sprite.activity=latest?.kind==='loading'?'Loading local model':latest?.kind==='context_retrieved'?'Reading handoff context':latest?.kind==='call_started'?(sprite.role==='admin'?'Reviewing the next action':sprite.role==='planner'?'Planning the next step':'Working on the mission'):latest?.kind==='tool_started'?(()=>{try{return JSON.parse(latest.message).action.replaceAll('_',' ');}catch{return 'Running a tool';}})():'';
  if(sprite.busy&&latest){const home=rooms[latest.room]||rooms.operations;sprite.tx=home[0]+(sprite.role==='planner'?-.35:.25);sprite.ty=home[1]+(sprite.index%3)*.32;}
  if(sprite.id==='Research Gent'&&backendOnline){sprite.busy=officeTelemetry.available&&['running','researching'].includes(officeTelemetry.research?.phase);sprite.activity=sprite.busy?'Reviewing local evidence':'';}
  if(sprite.id==='Training Gent'&&backendOnline){sprite.busy=(companyState?.training||[]).some(j=>j.state==='running');sprite.activity=sprite.busy?'Training local adapter':'';}
 }
}
const hoverPreview=document.createElement('div');hoverPreview.id='gent-hover-preview';hoverPreview.hidden=true;hoverPreview.setAttribute('role','tooltip');canvas.parentElement.append(hoverPreview);
let hoverTimer=null,leaveTimer=null,hoverSprite=null,pointerDown=null;
function clearHover(){clearTimeout(hoverTimer);clearTimeout(leaveTimer);hoverTimer=null;leaveTimer=null;hoverGent=null;hoverFloor=null;hoverSprite=null;hoverPreview.hidden=true;canvas.style.cursor='default';}
function positionHover(){
 if(hoverPreview.hidden||!hoverSprite?.hit)return;
 const stage=canvas.parentElement.getBoundingClientRect(),r=canvas.getBoundingClientRect(),h=hoverSprite.hit;
 const anchor={left:r.left-stage.left+h.x*r.width/canvas.width,right:r.left-stage.left+(h.x+h.w)*r.width/canvas.width,top:r.top-stage.top+h.y*r.height/canvas.height};
 const pos=previewPosition(anchor,stage,{width:hoverPreview.offsetWidth,height:hoverPreview.offsetHeight});hoverPreview.style.left=`${pos.left}px`;hoverPreview.style.top=`${pos.top}px`;
}
function showHover(s){
 if(drawerPinned)return;const model=modelForGent(s.id,s.role),look=characterFor(s.id,s.role);hoverSprite=s;hoverPreview.dataset.position=look.appearanceKey;hoverPreview.dataset.character=look.id;hoverPreview.style.setProperty('--gent-accent',look.accent);
 const activity=tourMode?`${s.officeActivity||officeAssignment(s).activity} · staged room activity; actual research is shown on the screens`:s.busy?s.activity||'Working':'At assigned workstation';
 hoverPreview.innerHTML=`<img src="${look.src}" alt="${esc(look.name)} original portrait"><div><strong>${esc(gentName(s.id))}</strong><span>${esc(look.name)} · ${esc(s.role)}</span><span>${esc(model)}</span><p>${esc(activity)}</p><small>Click for dossier & character choices</small></div>`;
 hoverPreview.hidden=false;positionHover();
}
function gentAt(e){
 const r=canvas.getBoundingClientRect(),x=(e.clientX-r.left)*canvas.width/r.width,y=(e.clientY-r.top)*canvas.height/r.height;
 return [...sprites].sort((a,b)=>b.paintOrder-a.paintOrder).find(s=>spriteContains(s.hit,x,y));
}
function floorAt(e){
 if(towerFilter!=='all')return null;const r=canvas.getBoundingClientRect(),x=(e.clientX-r.left)*canvas.width/r.width,y=(e.clientY-r.top)*canvas.height/r.height;
 return canvas.floorHits?.find(f=>x>=f.x&&x<=f.x+f.w&&y>=f.y&&y<=f.y+f.h);
}
canvas.addEventListener('pointermove',e=>{
 const screen=screenAt(e);if(screen&&!drawerPinned){clearHover();showDashboard(screen);return;}if(!dashboardPinned)closeDashboard();
 if(e.pointerType==='touch'||drawerPinned)return;const gent=gentAt(e),floor=floorAt(e),key=gent?`${gent.id}:${gent.role}`:null;hoverFloor=floor?.id??null;canvas.style.cursor=gent||floor?'pointer':'default';
 if(gent){clearTimeout(leaveTimer);leaveTimer=null;if(key===hoverGent&&!hoverPreview.hidden)return;clearTimeout(hoverTimer);hoverGent=key;hoverPreview.hidden=true;hoverTimer=setTimeout(()=>showHover(gent),180);}
 else{clearTimeout(hoverTimer);if(hoverGent&&!leaveTimer)leaveTimer=setTimeout(()=>{clearHover();leaveTimer=null;},160);}
});
canvas.addEventListener('pointerleave',()=>{clearTimeout(hoverTimer);clearTimeout(leaveTimer);leaveTimer=setTimeout(clearHover,160);if(!dashboardPinned)closeDashboard();});
canvas.addEventListener('pointerdown',e=>{pointerDown={x:e.clientX,y:e.clientY};});
canvas.addEventListener('pointerup',e=>{if(!pointerDown||Math.hypot(e.clientX-pointerDown.x,e.clientY-pointerDown.y)>8)return;pointerDown=null;const screen=screenAt(e);if(screen){showDashboard(screen,true);return;}const gent=gentAt(e);if(gent){showGent(gent.id,true,gent.role);return;}const floor=floorAt(e);if(floor)selectTowerFloor(String(floor.id));});
canvas.addEventListener('pointercancel',()=>{pointerDown=null;clearHover();});
document.addEventListener('keydown',e=>{if(e.key==='Escape'){$('close-gent').click();closeDashboard(true);}});
window.addEventListener('resize',clearHover);window.addEventListener('scroll',clearHover,{passive:true});
const dashboardPane=document.createElement('aside');dashboardPane.className='office-dashboard';dashboardPane.hidden=true;dashboardPane.setAttribute('aria-label','Live room dashboard');document.body.append(dashboardPane);
const dashboardControls=document.createElement('nav');dashboardControls.className='screen-controls';dashboardControls.setAttribute('aria-label','Room screen dashboards');walkingControls.after(dashboardControls);
const selectedRooms=[['CEO',10],['CFO',9],['CTO',12],['Operations',5]];
function dashboardButton(screen,floor){
 const button=document.createElement('button');button.type='button';button.textContent=screen.title;button.dataset.dashboard=screen.id;button.onclick=()=>showDashboard({...screen,floor},true,button);return button;
}
function populateDashboardDirectory(){
 $('dashboard-directory').replaceChildren(...selectedRooms.map(([title,floor])=>{
  const group=document.createElement('details');group.className='dashboard-group';const summary=document.createElement('summary');summary.textContent=title;group.append(summary,...screenDefinitions(floor).map(item=>dashboardButton(item,floor)));return group;
 }));
}
function updateDashboardControls(){
 const floor=towerFilter==='all'?10:Number(towerFilter);
 dashboardControls.replaceChildren(...screenDefinitions(floor).map(screen=>dashboardButton(screen,floor)));
 if(floor===0){const button=document.createElement('button');button.type='button';button.textContent='Open MCP & data';button.onclick=()=>{navigation.show('mcp');if(mcpFloor.hidden)$('inspect-mcp').click();};dashboardControls.append(button);}
}
function screenAt(e){
 if(gentAt(e))return null; // Foreground occupants occlude screens behind them.
 const r=canvas.getBoundingClientRect(),x=(e.clientX-r.left)*canvas.width/r.width,y=(e.clientY-r.top)*canvas.height/r.height;
 return canvas.dashboardHits?.find(s=>x>=s.x&&x<=s.x+s.w&&y>=s.y&&y<=s.y+s.h);
}
let dashboardOpener=null;
function closeDashboard(returnFocus=false){const opener=dashboardOpener;selectedDashboard=null;dashboardPinned=false;dashboardOpener=null;dashboardPane.hidden=true;if(returnFocus&&opener instanceof HTMLElement&&!opener.closest('[hidden]'))opener.focus({preventScroll:true});}
function showDashboard(screen,pinned=false,opener=null){
 if(dashboardPinned&&!pinned)return;
 const already=selectedDashboard?.id===screen.id&&selectedDashboard.floor===screen.floor&&dashboardPinned===pinned;
 selectedDashboard=screen;dashboardPinned=pinned;dashboardPane.dataset.dashboard=screen.id;
 if(pinned)dashboardOpener=opener||canvas;
 if(!already){renderDashboard();if(pinned)dashboardPane.querySelector('.close-dashboard')?.focus({preventScroll:true});}
}
function metric(key,label){
 const reading=observatory?.metrics?.[key],value=reading?.value,status=String(reading?.status||'Not connected').replaceAll('_',' ');
 const observed=Number.isFinite(reading?.observed_at)&&reading.observed_at>0?new Date(reading.observed_at).toLocaleString():typeof reading?.observed_at==='string'?reading.observed_at:'';
 const plain=value==null?'':Number.isFinite(value?.amount)&&/^[A-Z]{3}$/.test(value?.currency)?`${value.amount.toLocaleString(undefined,{maximumFractionDigits:2})} ${value.currency}`:typeof value==='object'?JSON.stringify(value,null,2).slice(0,4000):String(value).slice(0,2000);
 return `<section class="dashboard-metric"><h4>${esc(label)}</h4><p>${esc(status)}${reading?.source?' · '+esc(reading.source):''}</p>${plain?`<pre>${esc(plain)}</pre>`:''}${observed?`<small>Observed ${esc(observed)}</small>`:''}</section>`;
}
const gib=value=>Number.isFinite(value)?`${(value/2**30).toFixed(1)} GiB`:'Unavailable';
function customDashboard(screen){
 const intro=`<p>${esc(screen.detail)}</p>`;
 switch(screen.kind){
  case 'progress':{
   const stage=taskMilestone({events,working,status:runStatus,research:officeTelemetry.research});
   const recorded=[...events].reverse().find(e=>e.kind==='completion_review');let score=null;try{score=JSON.parse(recorded?.message);}catch{}
   const threshold=Number.isFinite(score?.criteria_score_percent)?`<p>Judge checklist: ${esc(score.criteria_score_percent)}%${Number.isFinite(score.minimum_score_percent)?` · target ${esc(score.minimum_score_percent)}%`:''}. Not a measure of general accuracy.</p>`:'';
   return `${intro}<strong>${esc(stage.label)}</strong>${stage.value==null?'':`<progress value="${stage.value}" max="100" aria-label="Estimated stage progress"></progress><p>${stage.value}% · stage estimate</p>`}<p>${esc(stage.detail)}</p>${threshold}${stage.label==='Idle research'&&officeTelemetry.research?.latest_note?.recommendation?`<h4>Latest research note</h4><p>${esc(safeAnswer(officeTelemetry.research.latest_note.recommendation).slice(0,500))}</p>`:''}<h4>Recent observable actions</h4>${events.length?`<ul>${activityRows().slice(0,8).map(e=>`<li>${esc(gentName(e.agent))} · ${esc(friendlyKind(e.kind))}</li>`).join('')}</ul>`:'<p>No task actions recorded.</p>'}`;
  }
  case 'team':{
   const roles=config?.organization?.roles;
   const crew=roles?.length?roles.map(r=>[r.title,r.responsibility]):sprites.map(s=>[s.id,{oversight:'Tracks scope and milestones.',finance:'Tracks usage and reported costs.',router:'Routes work and reviews capacity.',planner:'Reads background and plans the work.',worker:'Implements assigned changes.',judge:'Checks acceptance evidence.',tool:'Coordinates operations.',training:'Runs approved local evaluations.'}[s.role]||'Handles an assigned company role.']);
   return `${intro}${!config?'<p>Illustrative roster. Connect to load the configured company.</p>':''}<ul>${crew.map(([name,responsibility])=>`<li><strong>${esc(name)}</strong><br>${esc(responsibility)}</li>`).join('')}</ul>`;
  }
  case 'calendar':return `${intro}<ul class="integration-timeline">${milestones.map(([date,title,url])=>`<li><time datetime="${date}">${date}</time> · <a href="${url}" target="_blank" rel="noopener noreferrer">${esc(title)}</a></li>`).join('')}</ul>`;
  case 'finance':return intro+metric('azure_cost','Azure spending')+metric('subscriptions','Subscriptions used by the project');
  case 'exceptions':return intro+metric('exceptions','Configured exception source')+`<p>Local journal failures: ${esc(officeTelemetry.available?officeTelemetry.totals?.errors??'Unavailable':'Unavailable')}</p>`;
  case 'resources':return intro+`<ul><li>Host memory: ${gib(observatory?.host?.memory_total_bytes)}</li><li>Available storage: ${gib(observatory?.host?.storage_available_bytes)}</li><li>Local GPU: ${officeTelemetry.available&&Number.isFinite(officeTelemetry.hardware?.gpu_percent)?`${esc(officeTelemetry.hardware.gpu_percent)}%`:'Unavailable'}</li></ul>`+metric('azure_resources','Azure resources');
  case 'benchmarks':return `${intro}<p>No combined ranking is asserted. Use source scores as reference, then run identical tasks on the installed models.</p><ul><li><a href="https://arena.ai/leaderboard" target="_blank" rel="noopener noreferrer">Arena · human preferences</a></li><li><a href="https://www.swebench.com/" target="_blank" rel="noopener noreferrer">SWE-bench · issue resolution</a></li><li><a href="https://huggingface.co/spaces/open-llm-leaderboard/open_llm_leaderboard" target="_blank" rel="noopener noreferrer">Hugging Face · open models</a></li></ul>`;
  case 'app_insights':return intro+metric('app_insights','Application Insights');
  case 'docs':return `${intro}<ol><li><strong>Prompt &amp; definition of done.</strong> Capture the requested output and checks.</li><li><strong>Route by capacity and scope.</strong> Direct local response, reviewed team, or research team proposal when supported by the harness.</li><li><strong>Approve the frozen work.</strong> Tool permissions, artifacts and checks are explicit. A model cannot approve itself.</li><li><strong>Execute and review.</strong> Track stage events, then check the result against the acceptance criteria and native tests.</li></ol><p>MCP calls follow the current role and run policy. Optional cloud services do not bypass those rules.</p>`;
  default:return intro;
 }
}
function renderDashboard(){
 if(!selectedDashboard)return;
 const screen=selectedDashboard,active=dashboardPane.contains(document.activeElement),scroll=dashboardPane.scrollTop;
 if(screen.kind){
  dashboardPane.innerHTML=`<button type="button" class="close-dashboard" aria-label="Close dashboard">×</button><small>FLOOR ${screen.floor} / ${publicPreview?'PUBLIC PREVIEW':'DASHBOARD'}</small><h3>${esc(screen.title)}</h3>${customDashboard(screen)}`;
 }else{
  const detail=dashboardDetail(screen,officeTelemetry),points=(officeTelemetry.history||[]).map(p=>p[screen.series]).filter(v=>typeof v==='number'&&Number.isFinite(v));
  const max=Math.max(1,...points),coordinates=points.map((v,i)=>`${8+i*384/Math.max(1,points.length-1)},${84-v/max*68}`).join(' ');
  dashboardPane.innerHTML=`<button type="button" class="close-dashboard" aria-label="Close dashboard">×</button><small>FLOOR ${screen.floor} / ${officeTelemetry.available?'MEASURED LOCAL DATA':'DISCONNECTED'}</small><h3>${esc(detail.title)}</h3><strong>${esc(detail.value)}</strong>${points.length&&officeTelemetry.available?`<svg viewBox="0 0 400 96" role="img" aria-label="Recent measured ${esc(detail.title.toLowerCase())}"><path d="M8 84H392" stroke="#36515b"/><polyline points="${coordinates}" fill="none" stroke="#8cddc4" stroke-width="2"/></svg>`:''}<p>${esc(detail.detail)}</p>${officeTelemetry.available?`<ul>${detail.facts.map(f=>`<li>${esc(f)}</li>`).join('')}</ul><p class="research-note">${esc(safeAnswer(detail.note))}</p>`:'<p>Connect to a local harness to see this measurement.</p>'}<small>${detail.age!==null&&detail.age>20?'STALE · ':''}Updated ${esc(detail.updated)}${detail.age===null?'':` · ${detail.age}s ago`} · ${dashboardPinned?'Pinned':'Click screen to pin'}</small>`;
 }
 dashboardPane.querySelector('button').onclick=()=>closeDashboard(true);dashboardPane.hidden=false;dashboardPane.scrollTop=scroll;
 if(active)dashboardPane.querySelector('button').focus({preventScroll:true});
}
async function refreshOfficeTelemetry(){
 if(!config||officePollBusy||document.hidden)return;
 officePollBusy=true;
 try{const [office,extra]=await Promise.allSettled([api('/api/office/activity'),api('/api/local/observatory')]);officeTelemetry=office.status==='fulfilled'?office.value:{available:false};observatory=extra.status==='fulfilled'?extra.value:null;updateSpriteActivity();canvas.dataset.telemetryAt=String(officeTelemetry.sampled_at_ms||0);if(selectedDashboard&&!['team','calendar','benchmarks','docs'].includes(selectedDashboard.kind))renderDashboard();if(tourMode)updateSignal();}
 catch{officeTelemetry={...officeTelemetry,available:false};if(selectedDashboard)renderDashboard();}
 finally{officePollBusy=false;}
}
setInterval(refreshOfficeTelemetry,5000);
document.addEventListener('visibilitychange',()=>{if(!document.hidden)refreshOfficeTelemetry();});
let lastTowerFrame=0;
function frame(now=performance.now()){
 if(document.hidden||navigation.current()!=='building'||now-lastTowerFrame<(towerFilter==='all'?100:66)){requestAnimationFrame(frame);return;}lastTowerFrame=now;ensureSprites();
 const conferenceActive=Date.now()<conferenceUntil;
 const stats=renderTower(ctx,{crew:sprites,characterFor:(id,phase)=>crewLooks.get(appearanceKey(id,phase)),spriteFrames,filter:towerFilter,hoverGent,hoverFloor,time:now,preview:walkingPreview,tour:tourMode,reducedMotion:motionPreference.matches,conferenceActive:!tourMode&&conferenceActive,telemetry:officeTelemetry});
 const visualStates=sprites.map((s,i)=>s.visualState||officeAssignment(s,i).state),sleepers=visualStates.filter(s=>s==='sleeping').length,seated=visualStates.filter(s=>s==='seated').length,walking=visualStates.filter(s=>s==='walking').length,interacting=visualStates.filter(s=>s==='interacting').length;
 const summary=tourMode?`${sprites.length-stats.unassigned} Gents · ${walking} walking · ${interacting} interacting · ${seated} seated · ${sleepers} recharging · live screens`:`${stats.active} working · ${stats.resting} at their stations · ${sprites.length-stats.unassigned} unique Gents${stats.unassigned?' · More character art required':''}`;
 if(towerSummary.textContent!==summary)towerSummary.textContent=summary;
 canvas.dataset.active=String(stats.active);canvas.dataset.resting=String(stats.resting);
 updateCrewManifest();
 positionHover();
 requestAnimationFrame(frame);
}
setOfficeTour(tourMode);
if(publicPreview){
 for(const id of ['base','connect','tenant','client','api','login','token','logout','run','cancel','restart-company','watch-company'])$(id).disabled=true;
 $('consent-label').hidden=true;$('owned-discovery-refresh').disabled=true;
 showTaskSummary('Public preview','Explore the building and dashboards. No task, model or live connection is started.');
 const previewRoles=[['CEO','oversight'],['CFO','finance'],['CTO','router'],['Research Gent','planner'],['Engineer Gent','worker'],['Compliance Security & QA Engineer','judge'],['Operations Gent','tool'],['Training Gent','training']];
 sprites=previewRoles.map(([id,role],index)=>({id,role,index,color:colors[index%colors.length],busy:false,hit:null}));assignCrewLooks();
}
populateDashboardDirectory();updateDashboardControls();updateSignal();
if(tourMode)navigation.show('building');
requestAnimationFrame(frame);
mobileStatus();
if(!publicPreview&&(params.get('autoconnect')==='1'||!['localhost','127.0.0.1','[::1]'].includes(location.hostname)&&location.protocol==='https:'))$('connect').click();
