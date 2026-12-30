import assert from 'node:assert/strict';
import {chromium} from '@playwright/test';
const base='http://127.0.0.1:4189';
const browser=await chromium.launch({headless:true,executablePath:chromium.executablePath()});
try {
 const page=await browser.newPage({viewport:{width:390,height:844},deviceScaleFactor:1});
 const errors=[];page.on('pageerror',e=>errors.push(e.message));
 await page.goto(base+'/index.html');
 assert.equal(await page.getByRole('heading',{level:1}).count(),1);
 assert.equal(await page.locator('#results table tbody tr').count(),11);
 assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);
 await page.screenshot({path:'/tmp/metivolve-card-landing-mobile.png',fullPage:true});
 await page.setViewportSize({width:1440,height:960});
 await page.screenshot({path:'/tmp/metivolve-card-landing-desktop.png',fullPage:true});
 let count=0, submitted=null;
 await page.route('**/api/requests',async r=>{let d=r.request().postDataJSON();count++;if(d.type==='challenge')return r.fulfill({json:{ok:true,token:'synthetic-test-fixture',waitMs:0,expiresMs:600000,googleClientId:null}});submitted=d;return r.fulfill({status:503,json:{ok:false,message:'Delivery not configured'}});});
 await page.locator('#key-form input[type=checkbox]').check();await page.locator('#key-start').click();await page.getByText('Verified account sign-in is not configured.',{exact:false}).waitFor();assert.equal(await page.locator('#key-submit').isDisabled(),true);
 await page.locator('#idea').fill('Synthetic request for mocked UI test');await page.locator('#contract').fill('Example {cardId:string}');await page.locator('#endpoint-form input[type=checkbox]').check();
 await page.locator('#endpoint-form button').click();await page.getByText('Delivery not configured',{exact:true}).waitFor();
 assert.equal(submitted.type,'endpoint');assert.equal(submitted.challenge,'synthetic-test-fixture');assert.equal(submitted.consent,true);assert.equal(await page.locator('#idea').inputValue(),'Synthetic request for mocked UI test');
 assert.equal(count,3);assert.equal(errors.length,0);
 for (const p of ['api-docs.html','privacy-policy.html','terms-of-service.html','user-agreement.html','card-support.html','agents.html']) {await page.goto(base+'/'+p);assert.equal(await page.getByRole('heading',{level:1}).count(),1);}
 console.log('PASS: 390 px viewport; 11 group rows; restricted key request; mocked 503 preserves draft; six linked pages; no external email.');
}finally{await browser.close();}
