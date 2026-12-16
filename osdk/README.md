<!-- Auto-generated from osdk/ontology.mts + osdk/ontology.oac.kotoba. Do not hand-edit. -->
# com-junkawasaki/ukiyoe — Palantir OSDK & Kotoba OaC

- **Ontology RID**: `ri.ontology.main.ontology.com-junkawasaki-ukiyoe-v1`
- **Display Name**: Hokusai Rendering Engine Ontology
- **Verification State**: `hypothesis`
- **Canonical Interface**: `gov.DomainGovernedArtifact` (zero local interface duplication)
- **Canonical Parent Target**: `oac.SekaiShushuDomain`
- **Cross-Ontology Links (2)**: `hokusaiRenderingEngineToRepositoryAnchor` -> `gov.RepositoryAnchor`, `hokusaiRenderingEngineToCanonicalParent` -> `oac.SekaiShushuDomain`
- **Indexed Markdown Artifacts**: 2 (`osdk/docs-manifest.oac.kotoba`)

## Local ObjectTypes (6)
- `EngineStateMachine` (PK: `entityId`) — Represents a Rustate-based state machine managing engine lifecycle transitions such as initialization, frame loop, and shutdown.
- `RenderPipeline` (PK: `entityId`) — A wgpu-based GPU rendering pipeline that defines shader stages, surface configuration, and swapchain bindings.
- `SceneEntity` (PK: `entityId`) — An entity within the scene graph that holds A-Frame-derived components and spatial transforms.
- `DslArtifact` (PK: `entityId`) — A TSX-based DSL artifact that is parsed and code-generated into Rust source for UI or scene composition.
- `UiOverlay` (PK: `entityId`) — An overlay UI layer rendered on top of the 3D scene using HTML-like elements with Tailwind CSS styling.
- `TextureResource` (PK: `entityId`) — A GPU texture resource managed by the texture state machine, tracking upload status and memory allocation.
