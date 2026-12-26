// Rearrange the existing controls; requests, approval and building events stay shared.
export function simplifyCeoDesk({panel,enabled,model,extras=[]}) {
 if(!enabled||panel.dataset.simpleDesk)return;
 panel.dataset.simpleDesk='true';document.body.classList.add('ceo-desk');
 const desk=document.getElementById('request-desk');
 const legacy=document.createElement('details');legacy.className='ceo-advanced';
 const summary=document.createElement('summary');summary.textContent='Connection, history & advanced workflow';legacy.append(summary);
 for(const child of [...desk.children])legacy.append(child);
 desk.append(panel,legacy);panel.hidden=false;legacy.append(document.getElementById('company-controls'));document.getElementById('focus-request').textContent='Ask the CEO';
 panel.querySelector(':scope > small').textContent='YOUR LOCAL CEO';
 panel.querySelector(':scope > h3').textContent='Ask Qwen4';panel.querySelector(':scope > h3').title=model;
 panel.querySelector(':scope > p').textContent='Ask a question, describe an image to create, or attach files. Include the output format you want. The CEO answers directly or proposes a team for larger tasks.';
 const form=panel.querySelector('#ceo-plan-form'),advanced=document.createElement('details');advanced.className='ceo-advanced';
 const label=document.createElement('summary');label.textContent='Planning options';advanced.append(label);
 const prompt=document.getElementById('ceo-plan-message').closest('label');
 prompt.firstChild.textContent='Your prompt';document.getElementById('ceo-plan-message').placeholder='What would you like to know or create?';
 const files=document.getElementById('ceo-source-files'),fileLabel=files.closest('label');
 fileLabel.firstChild.textContent='Attach files';files.accept='.csv,.xlsx,.json,.png,.jpg,.jpeg,.webp';
 const keep=new Set([prompt,fileLabel,document.getElementById('ceo-source-file-manifest'),document.getElementById('ceo-plan-send'),document.getElementById('ceo-plan-new')]);
 for(const child of [...form.children])if(!keep.has(child))advanced.append(child);
 const help=document.createElement('p');help.className='hint';help.textContent='CSV, XLSX, JSON, PNG, JPEG or WebP · up to 8 files / 8 MiB. File and image work uses the existing local tools after review.';fileLabel.after(help);
 form.append(advanced);document.getElementById('ceo-plan-send').textContent='Send to CEO';
 document.getElementById('ceo-plan-new').textContent='New prompt';
 const more=document.createElement('details');more.className='ceo-advanced';
 const moreLabel=document.createElement('summary');moreLabel.textContent='Saved conversations, team review & tools';more.append(moreLabel);
 for(const element of extras)if(element)more.append(element);
 document.getElementById('ceo-plan-sessions').closest('label').after(more);
 more.prepend(document.getElementById('ceo-plan-sessions').closest('label'));
 panel.append(more);const activity=document.createElement('details');activity.className='ceo-advanced ceo-company-activity';const activityTitle=document.createElement('summary');activityTitle.textContent='Company activity & operations';activity.append(activityTitle);document.querySelector('main').after(activity);for(const section of document.querySelectorAll('section.activity,#learning-operations,.break-room'))activity.append(section);
 document.getElementById('focus-request').onclick=()=>{prompt.scrollIntoView({block:'center',behavior:'smooth'});document.getElementById('ceo-plan-message').focus();};
}

export function ceoMessageText(message,{compact=false}={}) {
 if(typeof message==='string')return message;
 if(['question','selection_review'].includes(message?.status))return message.question;
 if(compact&&message?.status==='ready')return 'Proposed team\n'+message.assignments.map((stage,i)=>`${i+1}. ${stage.actor}: ${stage.task}`).join('\n')+'\n\nDone when\n'+message.definition_of_done.map(item=>`• ${item}`).join('\n')+'\n\nReview the team and tools below to start this work.';
 return JSON.stringify(message,null,2);
}
