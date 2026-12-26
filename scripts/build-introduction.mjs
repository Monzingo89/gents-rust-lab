import { mkdir, readFile, writeFile, copyFile, rm } from 'node:fs/promises';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { achievementsSection } from '../web/site/achievements.mjs';
import { cookbookPage } from '../web/site/cookbook.mjs';
import { pages as contentPages, faq } from '../web/site/content.mjs';
const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const out = resolve(root, 'web/site/dist');
const production = process.argv.includes('--production');
const imageEvidence = JSON.parse(await readFile(resolve(root,'docs/evidence/local-image-showcase-2026-11-15.json'),'utf8'));
const imageBytes = await readFile(resolve(root,'web/assets/project/showcase/local-owl.png'));
if(createHash('sha256').update(imageBytes).digest('hex') !== imageEvidence.artifact.sha256) throw Error('Showcase asset differs from accepted evidence.');
const relocatedSources = new Map([['scripts/public_research.py','helpers/public_research.py'],['scripts/showcase_observer.py','service/showcase_observer.py']]);
const sourcePath = path => resolve(root,relocatedSources.get(path) ?? path);
const researchEvidence = JSON.parse(await readFile(resolve(root,'docs/evidence/local-public-research-2026-11-15.json'),'utf8'));
if(createHash('sha256').update(await readFile(sourcePath(researchEvidence.source.module))).digest('hex') !== researchEvidence.source.sha256) throw Error('Public research source differs from accepted evidence.');
const pythonReviewEvidence = JSON.parse(await readFile(resolve(root,'docs/evidence/local-python-review-submission-2026-11-15.json'),'utf8'));
for (const [path, expected] of [[pythonReviewEvidence.candidate.source_path,pythonReviewEvidence.candidate.source_sha256],[pythonReviewEvidence.host_acceptance.source_path,pythonReviewEvidence.host_acceptance.host_suite_sha256]]) {
  if(createHash('sha256').update(await readFile(resolve(root,path))).digest('hex') !== expected) throw Error('Python candidate or host checks differ from accepted evidence.');
}
const observerEvidence = JSON.parse(await readFile(resolve(root,'docs/evidence/local-observer-repair-2026-11-15.json'),'utf8'));
for (const [path, expected] of [[observerEvidence.source.path,observerEvidence.source.sha256],[observerEvidence.independent_acceptance.suite_path,observerEvidence.independent_acceptance.suite_sha256]]) {
  if(createHash('sha256').update(await readFile(sourcePath(path))).digest('hex') !== expected) throw Error('Observer source or frozen checks differ from reviewed evidence.');
}
const focusedEvidence = JSON.parse(await readFile(resolve(root,'docs/evidence/local-focused-context-2026-11-15.json'),'utf8'));
const companyTests = focusedEvidence.company_test_repair;
if (!companyTests.host_review_accepted || companyTests.positive_methods !== 6 || companyTests.frozen_mutation_cases !== 7 || companyTests.host_method_logic_edits !== false || !companyTests.final_named_case_audit || !companyTests.adopted_tests_only) throw Error('Company-authored test repair lacks complete scoped review.');
for (const item of [...companyTests.files, {path:companyTests.core_path,sha256:companyTests.core_sha256}]) {
  if(createHash('sha256').update(await readFile(resolve(root,item.path))).digest('hex') !== item.sha256) throw Error('Company tests or core differ from reviewed evidence.');
}
observerEvidence.reviewed_company_tests = companyTests;
const achievementContent = achievementsSection(JSON.parse(await readFile(resolve(root,'docs/evidence/local-image-showcase-2026-11-15.json'),'utf8')), JSON.parse(await readFile(resolve(root,'docs/evidence/reasoning-completion-2026-11-13.json'),'utf8')), await readFile(resolve(root,'docs/121-owned-mcp-cookbook.md'),'utf8'), JSON.parse(await readFile(resolve(root,'docs/evidence/local-context-repair-2026-11-15.json'),'utf8')), researchEvidence, pythonReviewEvidence, observerEvidence);
const pages = [...contentPages.map(page=>page.file==='index.html'?{...page,body:page.body+achievementContent}:page), cookbookPage(await readFile(resolve(root,'docs/121-owned-mcp-cookbook.md'),'utf8'))];
const hostedPreview = process.argv.includes('--vercel-preview');
const label = production ? 'Open-source preview' : hostedPreview ? 'Evaluation preview' : 'Local preview';
const escape = value => value.replaceAll('&','&amp;').replaceAll('"','&quot;').replaceAll('<','&lt;');
const sourceRevision = execFileSync('git',['rev-parse','HEAD'],{cwd:root,encoding:'utf8'}).trim();
const sourceDirty = Boolean(execFileSync('git',['status','--porcelain','--untracked-files=normal'],{cwd:root,encoding:'utf8'}).trim());
const version = JSON.parse(await readFile(resolve(root,'package.json'),'utf8')).version;
await rm(out, { recursive:true, force:true });
await mkdir(resolve(out,'assets'),{ recursive:true });
await mkdir(resolve(out,'.well-known'),{recursive:true});
await copyFile(resolve(root,'web/site/security.txt'),resolve(out,'.well-known/security.txt'));
for (const name of ['styles.css','app.mjs','calculator.mjs','icon.svg','support.mjs','onboarding.mjs']) await copyFile(resolve(root,'web/site/src',name),resolve(out,name));
await copyFile(resolve(root,'web/assets/project/showcase/local-owl.png'),resolve(out,'assets/local-owl.png'));
await copyFile(resolve(root,'web/site/src/office.webp'),resolve(out,'assets/office.webp'));
await copyFile(resolve(root,'web/assets/rooms/floor-0.png'),resolve(out,'assets/office.png'));
await copyFile(resolve(root,'web/assets/computer-readiness.js'),resolve(out,'computer-readiness.js'));
await copyFile(resolve(root,'web/assets/basic-answers.js'),resolve(out,'basic-answers.js'));
await copyFile(resolve(root,'web/assets/project/brand/gents-icon-transparent.ico'),resolve(out,'favicon.ico'));
await copyFile(resolve(root,'LICENSE'),resolve(out,'LICENSE.txt'));
for (const page of pages) {
  const structured = [{ '@context':'https://schema.org', '@type':'SoftwareApplication',name:'Metivolve',applicationCategory:'DeveloperApplication',operatingSystem:'macOS',softwareVersion:version,url:'https://metivolve.com/',downloadUrl:'https://github.com/Monzingo89/gents-rust-lab',sameAs:'https://github.com/Monzingo89/gents-rust-lab',license:'https://opensource.org/license/mit',description:'Free local agent-company project with reviewed permissions and recorded execution. Early access; task support is bounded.',offers:{'@type':'Offer',price:'0',priceCurrency:'USD'}}];
  if (['index.html','faq.html'].includes(page.file)) structured.push({'@context':'https://schema.org','@type':'FAQPage',mainEntity:faq.map(([name,text])=>({'@type':'Question',name,acceptedAnswer:{'@type':'Answer',text}}))});
  if (page.file === 'cookbook.html') structured.splice(0, structured.length, {'@context':'https://schema.org','@type':'TechArticle',headline:'Local MCP cookbook',description:page.description,url:'https://metivolve.com/cookbook',inLanguage:'en',about:'Project-owned local MCP tools'});
  const json = JSON.stringify(structured).replaceAll('<','\\u003c');
  const hash = createHash('sha256').update(json).digest('base64');
  const support = page.file === 'support.html';
  const onboarding = page.file === 'start.html';
  const canonical = 'https://metivolve.com/' + (page.file === 'index.html' ? '' : page.file.replace(/\.html$/, ''));
  const html = `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>${escape(page.title)}</title><meta name="description" content="${escape(page.description)}"><meta name="robots" content="${production ? 'index,follow,max-image-preview:large' : 'noindex,nofollow'}"><meta name="referrer" content="no-referrer"><meta name="color-scheme" content="light"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'self' 'sha256-${hash}'; style-src 'self'; img-src 'self'; base-uri 'none'; form-action 'none'; connect-src ${support ? "'self'" : "'none'"}; object-src 'none'"><meta property="og:title" content="${escape(page.title)}"><meta property="og:description" content="${escape(page.description)}"><meta property="og:type" content="website"><meta property="og:site_name" content="Metivolve"><link rel="canonical" href="${canonical}"><meta property="og:url" content="${canonical}"><meta property="og:image" content="https://metivolve.com/assets/office.png"><meta property="og:image:alt" content="Illustrated local server room for the Metivolve project"><meta name="twitter:card" content="summary_large_image"><link rel="icon" href="favicon.ico" type="image/x-icon"><link rel="stylesheet" href="styles.css"><script type="application/ld+json">${json}</script><script type="module" src="app.mjs"></script>${support ? '<script type="module" src="support.mjs"></script>' : ''}${onboarding ? '<script type="module" src="onboarding.mjs"></script>' : ''}</head><body><a class="skip" href="#main">Skip to content</a><header><div class="wrap"><nav aria-label="Main navigation"><a class="brand" href="index.html">Metivolve<span class="brand-note">Your local AI company</span></a><a href="start.html">Start a task</a><a href="guide.html">How it works</a><a href="index.html#achievements">Achievements</a><a href="capabilities.html">What works</a><a href="faq.html">FAQ</a><a href="cookbook.html">MCP cookbook</a><span class="pill">${label}</span></nav></div></header><main id="main" class="wrap">${page.body}</main><footer><div class="wrap"><div class="footer-links"><a href="guide.html">Guide</a><a href="support.html">Support</a><a href="privacy.html">Privacy</a><a href="terms.html">Terms</a><a href="readiness.html">Security &amp; readiness</a><a href="LICENSE.txt">MIT license</a><a href="https://github.com/Monzingo89/gents-rust-lab">Source</a></div><p>Metivolve · powered by the local Gents project · ${escape(version)} · ${label.toLowerCase()}; supported tasks and limitations are documented.<br>No analytics, remote models or task execution. Support messages use Resend only when submitted.</p></div></footer></body></html>`;
  await writeFile(resolve(out,page.file),html);
}
await writeFile(resolve(out,'robots.txt'),production ? 'User-agent: *\nAllow: /\nDisallow: /api/\nSitemap: https://metivolve.com/sitemap.xml\n' : 'User-agent: *\nDisallow: /\n');
await writeFile(resolve(out,'sitemap.xml'),'<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">'+pages.map(page=>'<url><loc>https://metivolve.com/'+(page.file==='index.html'?'':page.file.replace(/\.html$/,''))+'</loc></url>').join('')+'</urlset>\n');
await writeFile(resolve(out,'build-info.json'),JSON.stringify({version,source_revision:sourceRevision,source_dirty:sourceDirty,mode:production?'production':hostedPreview?'vercel-evaluation-preview':'local-preview',indexable:production,pages:pages.map(p=>p.file),asset_source:'Project-generated decorative server-room backdrop; web/assets/rooms/manifest.json',deployment_target:production?'production':hostedPreview?'vercel-preview':null},null,2)+'\n');
console.log(`Introduction built: ${out}; ${pages.length} pages; indexable=${production}; building does not deploy.`);
