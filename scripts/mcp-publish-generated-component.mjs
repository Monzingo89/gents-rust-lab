// Publish a host-controlled local capability candidate into the sealed review
// store.  The caller must have already run the Rust verifier; this adapter
// records that proof but never grants execution or promotion authority.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {parseArgs} from 'node:util';
import {resolve,relative,sep} from 'node:path';
import {pathToFileURL} from 'node:url';
import {publishComponentReview} from './mcp-component-store.mjs';

const root = new URL('../', import.meta.url);
const {values} = parseArgs({options:{directory:{type:'string'},company:{type:'string'},provision:{type:'string'},source_sha256:{type:'string'},tests_sha256:{type:'string'}}});
assert(typeof values.directory === 'string' && values.directory.length > 0, 'generated component directory is required');
assert(typeof values.company === 'string' && /^[a-z][a-z0-9-]{0,63}$/.test(values.company), 'generated component company is invalid');
assert(typeof values.provision === 'string' && /^[0-9a-f-]{36}$/.test(values.provision), 'generated component provision id is invalid');
assert(typeof values.source_sha256 === 'string' && /^[a-f0-9]{64}$/.test(values.source_sha256), 'generated source digest is invalid');
assert(typeof values.tests_sha256 === 'string' && /^[a-f0-9]{64}$/.test(values.tests_sha256), 'generated tests digest is invalid');
const directory = resolve(values.directory);
const relativeDirectory = relative(new URL('../', import.meta.url).pathname, directory).split(sep).join('/');
assert(relativeDirectory === `data/companies/${values.company}/capabilities/${values.provision}`, 'generated component directory must remain in the owner capability store');
const folder = pathToFileURL(directory.endsWith(sep) ? directory : directory + sep);
const source = await readFile(new URL('source.rs', folder), 'utf8');
const acceptance = await readFile(new URL('acceptance.rs', folder), 'utf8');
const qualification = await readFile(new URL('qualification.json', folder), 'utf8');
const proof = JSON.parse(qualification).proof;
assert(proof?.status === 'PASS' && proof.source_is_local_model_authored === true && proof.provider_cost_usd === 0, 'generated qualification proof is not a local PASS');
assert(proof.source_sha256 === values.source_sha256 && proof.tests_sha256 === values.tests_sha256, 'generated qualification identities changed');
const result = await publishComponentReview(root, {
  'source.rs': source,
  'acceptance.rs': acceptance,
  'qualification.json': qualification,
}, {
  company: values.company,
  fixture_id: 'generated-capability',
  provision_id: values.provision,
  source_sha256: values.source_sha256,
  tests_sha256: values.tests_sha256,
  provenance: 'ceo_capability_provisioning_v1',
});
console.log(JSON.stringify({component_id:result.id,status:result.status,execution_authorized:false,promotion_authorized:false,scope:'Sealed generated review package only; separate owner-scoped registration and run authorization remain required'}));
