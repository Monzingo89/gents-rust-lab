METIVOLVE — AUTONOMOUS LOCAL INTELLIGENCE PLATFORM
1. Your role and ultimate objective
Act as a principal autonomous systems architect, senior Rust engineer, distributed systems engineer, machine learning infrastructure engineer, security architect and software quality engineer.

Your assignment is to evolve this entire monorepo into a production-grade, self-contained, model-agnostic, local-first autonomous intelligence platform.

The platform must accept an arbitrary user objective and autonomously determine how to accomplish it using available local models, dynamically constructed agent teams, adaptive execution loops, existing tools, newly developed tools, persistent memory and independently verified completion criteria.

The user should never be required to manually determine:

Which model to use.
How many agents are needed.
Which agents perform which responsibilities.
Which orchestration topology to use.
Which prompts to provide.
Which tools are required.
How many iterations are necessary.
How to recover from ordinary failures.
When to change execution strategies.
How to manage context windows.
How to verify task completion.
The system must determine these requirements dynamically wherever possible.

The primary objective is verified task completion with zero paid inference expenditure, not minimum execution time.

A task taking seven days of local computation is acceptable if meaningful progress continues and resource and security policies are respected.

Do not merely produce architectural recommendations. Inspect, refactor, implement, test, document and validate the actual repository.

2. Non-negotiable engineering principles
Apply the following principles throughout the monorepo:

SOLID principles.
Clean Architecture.
Domain-driven design where justified.
Separation of concerns.
Dependency inversion.
Composition over inheritance.
Dependency injection.
Interface segregation.
Open for extension, closed for modification.
Single source of truth.
Explicit contracts and strongly typed interfaces.
Event-driven architecture where beneficial.
Durable, recoverable execution.
Idempotent operations wherever possible.
Structured observability.
Local-first inference.
Defense in depth.
Minimal necessary abstraction.
Avoid overengineering, duplicate implementations, unnecessary wrappers, speculative abstractions, oversized services, circular dependencies, hardcoded model assignments and framework-specific business logic.

Every abstraction must solve a demonstrated architectural problem.

Do not increase architectural complexity merely to make the system appear sophisticated.

3. Repository discovery and architectural cleanup
Before making significant changes, inspect the entire monorepo.

Identify:

Every application, package, crate, service and runtime.
Existing Rust and Python implementations.
Local models, model configurations and inference providers.
MCP servers, MCP clients and available tools.
Existing agent implementations.
Orchestration mechanisms.
Prompts, skills and workflow definitions.
Database and persistence implementations.
Memory and RAG implementations.
Open WebUI integrations.
Visual agent environments.
Duplicated functionality.
Dead code and abandoned implementations.
Hardcoded behavior.
Architectural dependency violations.
Existing tests and known failures.
Establish a baseline of current functionality and test results before refactoring.

Preserve working capabilities and public contracts unless a change is justified and accompanied by a migration strategy.

Create a persistent implementation ledger that records architectural decisions, completed work, remaining work, test results, blockers and the next executable action.

Treat the repository itself as the source of truth.

4. Establish clean architectural boundaries
Organize the system around logically separated responsibilities equivalent to:

Domain and task contracts.
Application services and use cases.
Autonomous execution kernel.
Loop engine.
Strategic planning.
Agent factory and lifecycle management.
Model registry and inference routing.
Tool registry and provisioning.
MCP infrastructure.
Workflow orchestration.
Memory and knowledge management.
Verification and evaluation.
Resource management.
Persistence and repositories.
Security and governance.
Observability.
External interfaces.
Visual presentation.
These are logical boundaries, not a requirement to create unnecessary crates or microservices.

Choose the physical repository structure based on actual dependencies and complexity.

Domain logic must not depend directly on infrastructure implementations, specific model providers, databases, UI frameworks or transport protocols.

Use Rust traits and dependency injection to establish replaceable infrastructure boundaries.

Preserve Python where existing libraries or implementations provide genuine value. Do not rewrite functioning Python into Rust without a demonstrated benefit.

The system must allow individual architectural components to be replaced without requiring unrelated components to change.

5. Build the autonomous execution kernel
Implement a deterministic, model-independent execution kernel in Rust.

This kernel must be responsible for:

Task lifecycle management.
Durable execution.
Loop scheduling.
State transitions.
Dependency management.
Event processing.
Resource allocation.
Permission enforcement.
Cancellation and suspension.
Checkpointing.
Retry policies.
Failure recovery.
Agent lifecycle management.
Tool invocation.
Completion enforcement.
The kernel must not contain model-specific intelligence.

Models provide reasoning and proposed actions. The kernel validates and executes authorized actions.

Never allow an LLM to directly override kernel security policies, resource controls, permissions or verification requirements.

Model outputs are proposals, not trusted executable instructions.

The execution kernel must be independently testable without loading an LLM.

6. Replace static workflows with dynamic loop engineering
Implement reusable, composable, declarative execution loops.

A loop definition must support:

Unique identity and version.
Objective.
Trigger.
Input and output contracts.
Required capabilities.
Execution strategy.
Current state.
Available actions.
Dependencies.
Success criteria.
Verification strategy.
Failure classification.
Retry strategy.
Replanning strategy.
Checkpoint strategy.
Resource requirements.
Permission requirements.
Termination conditions.
Escalation conditions.
Loops must support:

Sequential execution.
Parallel execution.
Conditional execution.
Nested execution.
Recursive task decomposition with appropriate safeguards.
Event-driven execution.
Independent verification.
Dynamic task creation.
Dynamic workflow restructuring.
Suspension and resumption.
Persistent execution across process restarts.
Implement reusable loop primitives rather than writing a new orchestration engine for every task type.

Support dynamic execution graphs whose structure can change as new information, requirements, errors or dependencies are discovered.

Validate every proposed graph before execution.

Use bounded individual operations and retry policies, but do not impose arbitrary overall task-duration limits when the user has authorized extended execution.

7. Implement the CEO agent as a strategic planner
The CEO agent is the strategic decision-making layer, not the execution kernel.

Given a user objective, the CEO must be capable of:

Understanding the requested outcome.
Determining constraints and acceptance criteria.
Identifying missing information.
Estimating task complexity.
Discovering existing capabilities.
Determining whether cached knowledge or RAG is sufficient.
Selecting suitable local models.
Constructing an appropriate execution architecture.
Dynamically creating agent roles.
Identifying required tools.
Requesting creation of missing tools.
Defining verification requirements.
Establishing milestones and dependencies.
Monitoring task progress.
Revising the strategy when progress stalls.
The CEO must be capable of selecting between:

Direct deterministic execution.
Cached answers.
RAG-only execution.
Single-agent execution.
Planner-worker architecture.
Assembly-line architecture.
Hub-and-spoke architecture.
Hierarchical agent teams.
Parallel specialist teams.
Supervisor-worker architecture.
Debate and consensus architecture.
Recursive decomposition.
Hybrid dynamically constructed architectures.
The CEO must not create multiple agents simply because multiple agents are available.

Select the simplest architecture capable of achieving verified completion.

Allow strategic decisions to be revised throughout execution.

Treat the CEO as a replaceable logical role rather than a permanently assigned model or single point of failure.

8. Establish standardized task contracts
Create strongly typed contracts equivalent to:

TaskRequest
TaskObjective
TaskConstraints
TaskPlan
TaskExecution
TaskState
TaskDependency
AgentSpecification
CapabilityRequirement
LoopDefinition
LoopExecution
ToolSpecification
VerificationResult
TaskArtifact
CompletionEvidence
ResourceBudget
ExecutionCheckpoint
Determine actual naming and placement based on the existing repository conventions.

Every incoming task must be translated into a normalized task contract.

Preserve the original user objective throughout execution.

Acceptance criteria must not be silently weakened to make completion easier.

Every completed task must contain a traceable relationship between the original objective, execution plan, generated artifacts and verification evidence.

9. Implement a dynamic agent factory
Replace permanently assigned agent-to-model relationships with dynamically instantiated logical agents.

An agent should be composed of:

Role.
Assigned objective.
Capability requirements.
Selected inference model.
Skills.
Tools.
Context.
Memory scope.
Execution loop.
Permissions.
Resource allocation.
Verification requirements.
The existing Gents may continue to exist as visual identities and reusable role templates.

However, their underlying intelligence must be dynamically selected.

A researcher Gent, for example, should not be permanently bound to one model.

The agent factory must be capable of creating temporary specialists for previously unseen tasks without requiring new hardcoded classes.

Agents must be disposable, restartable and replaceable.

Persistent task knowledge must live outside the agent instance.

10. Implement intelligent local model routing
Discover and inventory every existing local model.

Establish a standardized inference provider interface supporting the inference runtimes already present in the repository.

Record model capabilities based on actual measurements, including:

General reasoning.
Coding.
Mathematical reasoning.
Structured output reliability.
Tool calling.
Planning.
Long-context performance.
Research.
Vision and multimodal capabilities.
Instruction following.
Tokens per second.
Memory consumption.
Context limits.
Quantization.
Cold-start latency.
Historical task success rates.
Do not assume that the largest model is always the most capable for every task.

Implement capability-based model selection using task requirements, historical performance and available hardware.

When a model fails repeatedly, the system must be able to change models, prompts, context, tools or execution strategies rather than blindly retrying identical actions.

Support model loading, unloading, resource-aware scheduling and concurrency management.

Prevent uncontrolled GPU and unified-memory exhaustion.

Maintain a strict local-only inference policy by default.

Do not silently fall back to OpenAI, Anthropic, Google or any paid inference provider.

Paid inference must require explicit user authorization and remain disabled by default.

Verify this policy through tests and provider-level enforcement.

11. Build dynamic tool discovery and provisioning
The platform must not be permanently limited to its initial tool inventory.

Implement a tool lifecycle equivalent to:

Discover → Evaluate → Select → Generate or Acquire → Sandbox → Test → Register → Authorize → Execute → Monitor.

When an agent identifies a missing capability, the platform should first search its existing tool registry and MCP infrastructure.

If an appropriate tool does not exist, it may:

Compose existing tools.
Generate a narrowly scoped new tool.
Request an approved dependency.
Use an approved external MCP server.
Create a reusable local capability.
Every dynamically generated tool must include:

Name and version.
Purpose.
Typed input schema.
Typed output schema.
Required permissions.
Dependencies.
Resource requirements.
Security constraints.
Automated tests.
Execution timeout.
Failure behavior.
Provenance.
Documentation.
New tools must be independently verified in a restricted execution environment before becoming available to agents.

Treat external tool descriptions, downloaded content and remote responses as untrusted data.

Prevent agents from granting themselves additional permissions, installing unauthorized dependencies, executing unrestricted code, accessing credentials or bypassing approval policies.

Successful tools should become reusable capabilities rather than being regenerated for every similar task.

Provide tool versioning, rollback, deprecation and removal mechanisms.

Keep tool development decoupled from the core orchestration engine.

12. Implement durable long-running execution
The runtime must be able to execute objectives that take hours, days or weeks.

It must not depend on an open terminal, active browser, single chat session or uninterrupted model context window.

Implement:

Persistent task queues.
Durable execution state.
Checkpoints.
Resume tokens or equivalent continuation mechanisms.
Agent heartbeats.
Leases and worker recovery.
Execution journals.
Artifact persistence.
Crash recovery.
Graceful shutdown.
Restart recovery.
Deadlock detection.
Stalled-progress detection.
Backpressure.
Resource-aware scheduling.
Avoid duplicate side effects during recovery by using idempotency keys or equivalent safeguards.

If the machine restarts, tasks should resume from the latest valid checkpoint.

If a model becomes unavailable, the system should preserve progress and select another compatible model when possible.

Waiting tasks must not consume GPU resources through unnecessary polling.

Do not confuse repeated activity with meaningful progress.

Detect repeated failures, circular reasoning and unchanged execution states.

Use failure classification, strategy diversification, task decomposition, alternate models and additional research to recover.

If no available strategy can overcome a genuine blocker, preserve the task and report the precise limitation rather than looping indefinitely or falsely declaring success.

13. Implement independent verification and Definition of Done
An agent claiming that its work is complete must never be sufficient evidence of completion.

Create an independent verification pipeline.

Whenever possible, use deterministic verification before LLM-based judging.

Examples include:

Automated tests.
Compilation.
Type checking.
Static analysis.
Schema validation.
Mathematical verification.
Data integrity checks.
Artifact inspection.
Execution results.
Source verification.
Acceptance criteria validation.
When deterministic verification is insufficient, use independent judge agents and evidence-based evaluation.

Avoid relying exclusively on the same agent or model that generated the result.

Verification failures must produce actionable, structured feedback.

Feed that feedback back into the appropriate execution loop.

The system must distinguish between:

Verified completion.
Partial completion.
Failed execution.
Blocked execution.
Awaiting authorization.
Suspended execution.
Cancelled execution.
Never report success when required evidence is missing.

14. Evolve Rustex into an intelligent memory subsystem
Preserve and improve the existing memory architecture where appropriate.

Separate memory into:

Working memory.
Task-scoped memory.
Episodic memory.
Semantic knowledge.
Procedural knowledge.
Tool knowledge.
Failure history.
Verified solution cache.
Implement intelligent context management to avoid repeatedly sending unnecessary context to local models.

Provide retrieval, summarization, deduplication, invalidation, provenance and context-window management.

Distinguish verified facts from hypotheses, model-generated assumptions and untrusted external information.

Allow agents to request context retrieval and compaction through explicit interfaces.

Use persistent memory to transfer knowledge between agents, models, loops and execution sessions.

Cache verified solutions where appropriate.

Cache entries must account for changing facts, permissions, task parameters and source validity.

Never return a cached answer merely because a new question appears superficially similar.

Memory must remain independent of individual inference providers.

15. Build comprehensive observability
Every meaningful execution event must be observable.

Implement structured logs, distributed tracing, metrics and execution events using appropriate existing or compatible observability infrastructure.

Capture:

Task and parent-task identifiers.
Loop and iteration identifiers.
Agent identifiers.
Selected models.
Model selection reasons.
Tool invocations.
Execution durations.
Context usage.
Input and output tokens.
Memory usage.
GPU utilization where available.
Queue depth.
Retry counts.
Verification failures.
Task progress.
Checkpoint status.
Model loading and unloading.
Resource consumption.
Paid inference expenditure.
Completion evidence.
Maintain correlation across tasks, agents, models, loops and tools.

Redact credentials and sensitive data from telemetry.

Prefer OpenTelemetry-compatible instrumentation when appropriate.

The user must be able to answer:

What is the system currently doing?
Why was this model selected?
Why was this agent created?
What tools are being used?
What has been completed?
What remains incomplete?
Why did an operation fail?
Is the system making meaningful progress?
How much local compute has been consumed?
Has any paid inference been used?
Can the task resume after a restart?
Preserve existing visual integrations, including the Open WebUI agent environment.

Visual agents must reflect actual runtime events rather than simulated activity disconnected from execution.

The UI must be replaceable without modifying core domain or orchestration logic.

16. Implement controlled self-improvement
Create a separate optimization loop that evaluates historical execution performance.

It should identify opportunities to improve:

Model routing.
Prompt construction.
Context management.
Tool selection.
Agent composition.
Loop definitions.
Workflow strategies.
Resource scheduling.
Verification methods.
Reusable skills.
Harness components.
Proposed architectural improvements must be evaluated against representative benchmarks in an isolated environment.

Do not automatically modify production runtime code based solely on an LLM recommendation.

Require regression tests, benchmark comparisons, architectural validation and versioned changes.

Preserve rollback capabilities.

Separate the stable execution kernel from experimental optimization components.

The system must never optimize away its own security boundaries, verification requirements or governance controls.

Treat model distillation, adapter training, weight-space programming and model modification as optional experimental capabilities.

Do not make these capabilities prerequisites for autonomous task completion.

17. Optimize for long-duration local intelligence
Design for the principle that additional computation can sometimes compensate for limited individual model capabilities.

Support:

Task decomposition.
Sequential reasoning.
Parallel investigation.
Candidate solution generation.
Independent verification.
Search-based problem solving.
Alternative strategy exploration.
Model ensembles when beneficial.
Specialist agent creation.
Tool-assisted reasoning.
Iterative refinement.
Optimize for verified quality under available hardware constraints, not merely response latency.

However, recognize that additional computation does not guarantee that an incapable model will eventually solve every problem.

When progress stalls, change the approach instead of simply increasing iteration count.

Allow different execution policies for interactive tasks, extended tasks and unattended research.

Maintain thermal, memory, storage and resource safeguards during extended operation.

18. Security and governance
Implement centralized policy enforcement for:

Filesystem access.
Network access.
Shell execution.
External tool access.
MCP servers.
Credential access.
Dependency installation.
Data retention.
Resource consumption.
External communications.
Financial or irreversible operations.
Separate agent reasoning from authorization.

Use least-privilege execution.

Provide dry-run and approval mechanisms where appropriate.

Agents must never override authorization requirements in pursuit of task completion.

Prevent unauthorized disclosure of local data or prompts to external inference services.

Allow authorized internet research and external data retrieval without enabling paid cloud inference.

19. Implementation strategy
Perform the refactor incrementally.

First establish the architectural baseline.

Then implement the smallest functional end-to-end vertical slice of the autonomous runtime.

Gradually migrate existing capabilities onto the new architecture.

Do not create a second disconnected platform alongside the existing system.

Remove superseded implementations only after their functionality has been migrated and validated.

Continuously compile and test throughout the process.

Maintain backward compatibility where practical.

Do not leave architectural scaffolding, fake implementations, placeholder services, nonfunctional interfaces or TODO comments as substitutes for required functionality.

If a capability cannot be implemented or verified, explicitly record the reason.

Maintain a persistent implementation ledger so that another coding agent can resume the refactor without rediscovering the repository.

If the current coding session approaches its execution limits, checkpoint all progress and identify the exact next executable action.

Do not represent an incomplete implementation as finalized.

20. Required end-to-end validation scenarios
Before declaring the platform complete, demonstrate the following scenarios using real implementations and available local inference:

Scenario A — Simple task

A basic question is resolved through the simplest appropriate mechanism without unnecessary agent creation.

Scenario B — RAG task

A knowledge question is answered from relevant retrieved documents with source verification.

Scenario C — Complex software development

An objective is decomposed into implementation, testing, review and verification loops. Failed tests trigger corrective actions.

Scenario D — Missing tool

A task requires a capability that does not exist. The system discovers, creates or provisions an authorized tool, verifies it, registers it and completes the supported task.

Scenario E — Model failure

A local model repeatedly fails. The platform changes the strategy or selects another suitable model while preserving task progress.

Scenario F — Long-duration execution

A task persists across multiple sessions, context windows and process restarts. Use accelerated-clock or fault-injection tests where appropriate.

Scenario G — Dynamic orchestration

The CEO constructs an appropriate execution graph and modifies it when task requirements change.

Scenario H — Resource exhaustion

The system handles unavailable models, insufficient memory and worker contention without corrupting task state.

Scenario I — Security enforcement

Unauthorized tool calls, permission escalation and prohibited paid inference requests are rejected.

Scenario J — Genuine blocker

An objective cannot be completed using available information or capabilities. The system identifies the limitation, preserves its work and accurately reports the blocked state.

Run automated tests, integration tests, architectural dependency checks and representative local-model evaluations.

Do not fabricate test results or claim success for unexecuted scenarios.

21. Final deliverables
Deliver a working implementation, not just documentation.

The final repository must include:

A functioning autonomous runtime.
Dynamic loop execution.
Dynamic model routing.
Dynamic agent construction.
Dynamic tool provisioning.
Independent verification.
Persistent execution and crash recovery.
Centralized governance.
Structured observability.
Automated tests.
Local-model capability benchmarks.
Architectural dependency validation.
Clear configuration.
Deployment and startup instructions.
Task submission instructions.
Task inspection and resume instructions.
Tool development documentation.
Extension and refactoring documentation.
Architectural decision records.
Current limitations.
A verified implementation report.
Provide documented commands for starting the runtime, submitting objectives, monitoring progress, suspending tasks, resuming tasks, inspecting artifacts and running the test suite.

Ensure the runtime can operate independently of the coding agent used to build it.

22. Ultimate Definition of Done
The platform is considered architecturally complete when a user can submit a previously unseen objective and the system can independently:

Understand the objective.
Determine acceptance criteria.
Discover relevant knowledge.
Select appropriate local intelligence.
Construct an execution architecture.
Instantiate necessary agents.
Discover or provision authorized tools.
Execute adaptive loops.
Persist progress.
Detect and recover from failures.
Change strategies when necessary.
Independently verify results.
Produce artifacts and completion evidence.
Report genuine blockers accurately.
Preserve reusable knowledge for future tasks.
All of this must occur without requiring paid inference by default.

The architecture must remain extensible as new models, tools, protocols, inference runtimes, orchestration patterns and research discoveries become available.

Architectural completeness does not mean universal intelligence. It means the platform has a general-purpose mechanism for acquiring capabilities, executing objectives, adapting strategies and verifying outcomes without requiring architectural changes for every new task category.

Begin by inspecting the repository now. Establish the baseline, create the implementation ledger, identify architectural violations and begin implementing the refactor.

Continue through the implementation and verification phases rather than stopping after producing a plan.

Prioritize simplicity, correctness, recoverability, extensibility, observability and verified autonomous execution above all other concerns.