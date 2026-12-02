// Reads only files explicitly selected by the owner. Server validation remains authoritative.
export async function prepareSourceFiles(files,{inventorySupported=true,kind='mixed',idPrefix='attached'}={}) {
 const selected = Array.from(files);
 if(!inventorySupported&&selected.some(f=>/\.(csv|xlsx)$/i.test(f.name)))throw Error('The connected harness does not support inventory attachments. Restart it with the updated local code before attaching CSV/XLSX.');
 const imageKind=kind==='image',mixedKind=kind==='mixed';
 if(kind!=='table'&&!imageKind&&!mixedKind)throw Error('Unsupported attachment kind');
 if (selected.length > 8 || selected.reduce((n,f)=>n+f.size,0)>8*1024*1024) throw Error('Select at most eight files, 8 MiB total');
 if(!imageKind&&selected.filter(f=>f.name.endsWith('.json')).reduce((n,f)=>n+f.size,0)>32768)throw Error('JSON tables are limited to 32768 bytes total');
 const paths=new Set(), uploads=[];
 for (const file of selected) {
  const json=!imageKind&&file.name.endsWith('.json');
  const image=(imageKind||mixedKind)&&/\.(png|jpe?g|webp)$/i.test(file.name);
  const validName=imageKind?/^[A-Za-z0-9][A-Za-z0-9_.-]*\.(png|jpe?g|webp)$/i.test(file.name):mixedKind?(image||/^[A-Za-z0-9][A-Za-z0-9_.-]*\.(json|csv|xlsx)$/i.test(file.name)):/^[A-Za-z0-9][A-Za-z0-9_.-]*\.(json|csv|xlsx)$/i.test(file.name);
  if (!validName||file.name.length>120||paths.has(file.name.toLowerCase())||(json?file.size>8192:!file.size)||(!json&&!image&&!/\.(csv|xlsx)$/i.test(file.name))) throw Error(imageKind?'Use unique plain .png, .jpg, .jpeg or .webp filenames; each image must be nonempty and fit the 8 MiB total limit':'Use unique plain .json, .csv or .xlsx filenames; JSON is limited to 8192 bytes each');
  const id=`${idPrefix}-${uploads.length+1}-${file.name.replace(/[^A-Za-z0-9_-]/g,'-')}`.slice(0,40);
  if(uploads.some(f=>f.id===id))throw Error('Attached input IDs collide; rename the files');
  const bytes=new Uint8Array(await file.arrayBuffer());
  if(bytes.length!==file.size)throw Error('Attached file changed while reading');
  // JSON retains its original UTF-8/BOM semantics. Binary documents never pass
  // through text decoding; the bounded native worker validates their contents.
  const chunks=[];
  if(!json)for(let start=0;start<bytes.length;start+=8192)chunks.push(Array.from(bytes.subarray(start,start+8192),b=>b.toString(16).padStart(2,'0')).join(''));
  const content=json?{text:new TextDecoder('utf-8',{fatal:true,ignoreBOM:true}).decode(bytes)}:{bytes_hex:chunks.join('')};
  paths.add(file.name.toLowerCase());uploads.push({id,path:file.name,...content});
 }
 return uploads;
}
