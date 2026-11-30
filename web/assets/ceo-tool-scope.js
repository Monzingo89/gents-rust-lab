// This is a ceiling on a proposal. Existing frozen approval and runtime grants
// remain authoritative; choosing a tool here never permits its execution.
export function planningConstraints(retained, selection, catalog) {
 if(retained!=null)return structuredClone(retained);
 const result={};
 if(selection.separate===true)result.separate_source_writers=true;
 if(selection.limited===true) {
  const tools=selection.tools,known=new Set(catalog??[]);
  if(!Array.isArray(tools)||tools.length>128||new Set(tools).size!==tools.length||tools.some(tool=>typeof tool!=='string'||!known.has(tool)))throw Error('Choose unique tools from the connected harness');
  result.tool_ceiling=[...tools];
 }
 return Object.keys(result).length?result:undefined;
}
