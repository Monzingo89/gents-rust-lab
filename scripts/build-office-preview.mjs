// Build a disconnected Vercel preview, not a deployment of the local company.
import { spawnSync } from 'node:child_process';
import { copyFile, lstat, mkdir, readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { resolve, relative, dirname } from 'node:path';

const root = resolve(import.meta.dirname, '..');
const out = resolve(root, 'site/office-preview-dist');
const call = (bin, args, env = process.env) => {
  const result = spawnSync(bin, args, {cwd:root, env, encoding:'utf8'});
  if(result.error || result.status !== 0) throw Error(`${bin} failed: ${result.stderr || result.error}`);
  return result.stdout.trim();
};
await rm(out, {recursive:true, force:true});
console.log(call('npm', ['run', 'build', '--', '--base=./', '--outDir', '../site/office-preview-dist'], {...process.env,VITE_GENTS_PUBLIC_PREVIEW:'1'}));
const digest = call('git', ['rev-parse','HEAD']);
const files = call('git', ['ls-files','-z','web/assets']).split('\0').filter(Boolean);
for(const repoPath of files){
  // Vite cannot discover dynamic art URLs. Only ship tracked visual art, never
  // room prompts, manifests, documentation, environment files or source maps.
  if(!/^web\/assets\/(?:gents|rooms)\/[a-z0-9-]+\.(?:png|webp|jpg|jpeg|svg)$/i.test(repoPath)) continue;
  const from=resolve(root,repoPath),to=resolve(out,repoPath.slice(4));
  if(!(await lstat(from)).isFile()) throw Error('Unexpected visual asset.');
  await mkdir(dirname(to),{recursive:true});await copyFile(from,to);
}
const outputAllow=/^(?:index\.html|favicon\.(?:png|ico)|assets\/(?:[a-zA-Z0-9_.-]+\.(?:js|css|png|ico|webp|jpg|jpeg|svg|woff2)|(?:gents|rooms)\/[a-zA-Z0-9-]+\.(?:png|webp|jpg|jpeg|svg)))$/;
const check=async(dir)=>{
  for(const item of await readdir(dir,{withFileTypes:true})){
    const child=resolve(dir,item.name);
    if(item.isDirectory()) await check(child);
    else if(!item.isFile() || !outputAllow.test(relative(out,child))) throw Error('Preview output contains an unexpected path.');
  }
};
await check(out);
let index=await readFile(resolve(out,'index.html'),'utf8');
if(!index.includes('name="robots"'))index=index.replace('<head>','<head><meta name="robots" content="noindex,nofollow"><meta name="gents-mode" content="disconnected-preview">');
await writeFile(resolve(out,'index.html'),index);
await writeFile(resolve(out,'preview-build.json'),JSON.stringify({revision:digest,mode:'disconnected-preview'})+'\n');
await writeFile(resolve(out,'robots.txt'),'User-agent: *\nDisallow: /\n');
await writeFile(resolve(out,'vercel.json'),JSON.stringify({
  framework:null, buildCommand:null, installCommand:null, outputDirectory:'.',
  headers:[{source:'/(.*)',headers:[
    {key:'Content-Security-Policy',value:"default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'; object-src 'none'"},
    {key:'X-Robots-Tag',value:'noindex, nofollow'},
    {key:'Referrer-Policy',value:'no-referrer'},
    {key:'X-Content-Type-Options',value:'nosniff'},
  ]}]
},null,2)+'\n');
console.log('Verified disconnected preview file inventory; no server functions or live endpoints.');
