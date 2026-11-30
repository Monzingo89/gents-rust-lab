import test from 'node:test';
import assert from 'node:assert/strict';
import {prepareSourceFiles} from '../web/assets/ceo-source-files.js';
const file=(name,text)=>new File([text],name);
test('selected UTF-8 bytes survive without normalization and get bounded unique IDs',async()=>{
 const text='[ {"name":"café", "n":1} ]\r\n';
 const result=await prepareSourceFiles([file('input.json',text),file('other.json','[]')]);
 assert.equal(result[0].text,text);assert.equal(result[0].path,'input.json');assert.notEqual(result[0].id,result[1].id);
 const bom=await prepareSourceFiles([file('bom.json','\ufeff[]')]);assert.equal(bom[0].text,'\ufeff[]');
});
test('rejects invalid names, duplicate names, oversized and invalid UTF-8 files',async()=>{
 for(const files of [[file('../a.json','[]')],[file('a.json','[]'),file('a.json','[]')],[file('a.json',' '.repeat(8193))],Array.from({length:9},(_,i)=>file(`${i}.json`,'[]')),[new File([new Uint8Array([255])],'bad.json')]])await assert.rejects(prepareSourceFiles(files));
});
test('CSV and XLSX preserve exact bytes without treating a page as the inventory',async()=>{
 const csv='ID,Description\r\n'+ '00001,same item\r\n'.repeat(1000);
 const binary=new Uint8Array([0x50,0x4b,0xff,0,0x80]);
 const files=await prepareSourceFiles([file('inventory.CSV',csv),new File([binary],'inventory.xlsx')]);
 assert.equal(Buffer.from(files[0].bytes_hex,'hex').toString('utf8'),csv);
 assert.deepEqual(new Uint8Array(Buffer.from(files[1].bytes_hex,'hex')),binary);
 assert.equal(files[0].text,undefined);assert.equal(files[1].text,undefined);
 assert.equal(files[0].rows,undefined);
});
test('combined limits, ambiguous casing and empty documents are rejected',async()=>{
 for(const files of [[file('a.csv','')],[file('a.xlsx','')],[file('a.csv','ID\n1'),file('A.CSV','ID\n2')],[file('a.csv','x'.repeat(8*1024*1024+1))],[file('a.JSON','[]')],Array.from({length:5},(_,i)=>file(`${i}.json`,' '.repeat(8192)) )])await assert.rejects(prepareSourceFiles(files));
});
test('a running legacy harness retains JSON support and rejects binary attachments before dispatch',async()=>{
 assert.equal((await prepareSourceFiles([file('input.json','[]')],{inventorySupported:false}))[0].text,'[]');
 await assert.rejects(prepareSourceFiles([file('input.csv','ID\n00001\n')],{inventorySupported:false}),/connected harness does not support inventory attachments/);
});
