import {
  type InterfaceType,
  type ObjectType,
  OntologyEntityTypeEnum,
  defineCreateObjectAction,
  defineLink,
  defineObject,
  importOntologyEntity,
  importSharedPropertyType,
} from "@osdk/maker";

const str = () => ({ type: "string" as const });
const int = () => ({ type: "integer" as const });
const dbl = () => ({ type: "double" as const });
const bool = () => ({ type: "boolean" as const });
const ts = () => ({ type: "timestamp" as const });

const oneOf = (values: readonly string[]) => ({
  type: "oneOf" as const,
  oneOf: values.map((value) => ({
    label: value,
    value: { type: "string" as const, string: value },
  })),
});

const reqStr = () => ({ customParameterType: "string" as const, required: true });
const reqInt = () => ({ customParameterType: "integer" as const, required: true });
const reqDbl = () => ({ customParameterType: "double" as const, required: true });
const reqBool = () => ({ customParameterType: "boolean" as const, required: true });
const reqTs = () => ({ customParameterType: "timestamp" as const, required: true });
const reqChoice = (values: readonly string[]) => ({
  customParameterType: "string" as const,
  required: true,
  allowedValues: oneOf(values),
});

// Canonical SharedPropertyTypes imported from com-junkawasaki/west-manifest governance-core (zero local duplication)
export const sptValidationDigest = importSharedPropertyType({
  apiName: "validationDigest",
  packageName: "gov",
  typeHint: "string",
});
export const sptExecutionMode = importSharedPropertyType({
  apiName: "executionMode",
  packageName: "gov",
  typeHint: "string",
});
export const sptEgressPermitted = importSharedPropertyType({
  apiName: "egressPermitted",
  packageName: "gov",
  typeHint: "boolean",
});
export const sptGovernanceStatus = importSharedPropertyType({
  apiName: "governanceStatus",
  packageName: "gov",
  typeHint: "string",
});

// Canonical InterfaceType imported from west-manifest.governance-core
export const extDomainGovernedArtifact = {
  __type: OntologyEntityTypeEnum.INTERFACE_TYPE,
  apiName: "gov.DomainGovernedArtifact",
  displayMetadata: {
    displayName: "DomainGovernedArtifact",
    description: "Canonical governed artifact interface imported from west-manifest governance-core.",
  },
  status: { type: "active" as const },
  extendsInterfaces: [],
  links: [],
  propertiesV2: {
    "gov.validationDigest": { required: true, sharedPropertyType: sptValidationDigest },
    "gov.executionMode": { required: true, sharedPropertyType: sptExecutionMode },
    "gov.egressPermitted": { required: true, sharedPropertyType: sptEgressPermitted },
    "gov.governanceStatus": { required: true, sharedPropertyType: sptGovernanceStatus },
  },
  propertiesV3: {
    "gov.validationDigest": { required: true, sharedPropertyType: sptValidationDigest },
    "gov.executionMode": { required: true, sharedPropertyType: sptExecutionMode },
    "gov.egressPermitted": { required: true, sharedPropertyType: sptEgressPermitted },
    "gov.governanceStatus": { required: true, sharedPropertyType: sptGovernanceStatus },
  },
} as const;
importOntologyEntity(extDomainGovernedArtifact as unknown as Parameters<typeof importOntologyEntity>[0]);

// Canonical parent ObjectTypes imported for cross-ontology defineLink
export const extRepositoryAnchor = {
  __type: OntologyEntityTypeEnum.OBJECT_TYPE,
  apiName: "gov.RepositoryAnchor",
  displayName: "Repository Anchor",
  pluralDisplayName: "Repository Anchors",
  primaryKeyPropertyApiName: "repoId",
  titlePropertyApiName: "repoId",
  properties: [
    { apiName: "repoId", type: "string", displayName: "Repository ID" },
    { apiName: "org", type: "string", displayName: "Owned Organization" },
    { apiName: "verificationState", type: "string", displayName: "Verification State" },
  ],
} as const;
importOntologyEntity(extRepositoryAnchor as unknown as Parameters<typeof importOntologyEntity>[0]);

export const extCanonicalParent = {
  __type: OntologyEntityTypeEnum.OBJECT_TYPE,
  apiName: "oac.SekaiShushuDomain",
  displayName: "Sekai Shushu Domain",
  pluralDisplayName: "Sekai Shushu Domains",
  primaryKeyPropertyApiName: "domainId",
  titlePropertyApiName: "domainId",
  properties: [
    { apiName: "domainId", type: "string", displayName: "Canonical Parent ID" },
    { apiName: "canonicalCode", type: "string", displayName: "Canonical Code" },
  ],
} as const;
importOntologyEntity(extCanonicalParent as unknown as Parameters<typeof importOntologyEntity>[0]);

const interfaceMapping = [
  {
    implements: extDomainGovernedArtifact as unknown as InterfaceType,
    propertyMapping: [
      { interfaceProperty: "gov.validationDigest", mapsTo: "validationDigest" },
      { interfaceProperty: "gov.executionMode", mapsTo: "executionMode" },
      { interfaceProperty: "gov.egressPermitted", mapsTo: "egressPermitted" },
      { interfaceProperty: "gov.governanceStatus", mapsTo: "governanceStatus" },
    ],
  },
];

export const objEngineStateMachine = defineObject({
  apiName: "EngineStateMachine",
  displayName: "Engine State Machine",
  pluralDisplayName: "Engine State Machines",
  description: "Represents a Rustate-based state machine managing engine lifecycle transitions such as initialization, frame loop, and shutdown.",
  primaryKeyPropertyApiName: "entityId",
  titlePropertyApiName: "entityId",
  implementsInterfaces: interfaceMapping,
  properties: {
    entityId: str(),
    stateName: str(),
    currentState: str(),
    transitionCount: int(),
    lastTransitionAt: ts(),
    isRunning: bool(),
    repositoryAnchorId: str(),
    canonicalTargetId: str(),
    ontologyVerificationState: str(),
    validationDigest: { type: "string" as const, sharedPropertyType: sptValidationDigest },
    executionMode: { type: "string" as const, sharedPropertyType: sptExecutionMode },
    egressPermitted: { type: "boolean" as const, sharedPropertyType: sptEgressPermitted },
    governanceStatus: { type: "string" as const, sharedPropertyType: sptGovernanceStatus },
    createdAt: ts(),
    updatedAt: ts(),
  },
});

export const objRenderPipeline = defineObject({
  apiName: "RenderPipeline",
  displayName: "Render Pipeline",
  pluralDisplayName: "Render Pipelines",
  description: "A wgpu-based GPU rendering pipeline that defines shader stages, surface configuration, and swapchain bindings.",
  primaryKeyPropertyApiName: "entityId",
  titlePropertyApiName: "entityId",
  implementsInterfaces: interfaceMapping,
  properties: {
    entityId: str(),
    pipelineName: str(),
    shaderStageCount: int(),
    swapchainFormat: str(),
    renderPassCount: int(),
    isGpuBound: bool(),
    repositoryAnchorId: str(),
    canonicalTargetId: str(),
    ontologyVerificationState: str(),
    validationDigest: { type: "string" as const, sharedPropertyType: sptValidationDigest },
    executionMode: { type: "string" as const, sharedPropertyType: sptExecutionMode },
    egressPermitted: { type: "boolean" as const, sharedPropertyType: sptEgressPermitted },
    governanceStatus: { type: "string" as const, sharedPropertyType: sptGovernanceStatus },
    createdAt: ts(),
    updatedAt: ts(),
  },
});

export const objSceneEntity = defineObject({
  apiName: "SceneEntity",
  displayName: "Scene Entity",
  pluralDisplayName: "Scene Entitys",
  description: "An entity within the scene graph that holds A-Frame-derived components and spatial transforms.",
  primaryKeyPropertyApiName: "entityId",
  titlePropertyApiName: "entityId",
  implementsInterfaces: interfaceMapping,
  properties: {
    entityId: str(),
    entityLabel: str(),
    componentCount: int(),
    transformMatrix: str(),
    isVisible: bool(),
    spawnedAt: ts(),
    repositoryAnchorId: str(),
    canonicalTargetId: str(),
    ontologyVerificationState: str(),
    validationDigest: { type: "string" as const, sharedPropertyType: sptValidationDigest },
    executionMode: { type: "string" as const, sharedPropertyType: sptExecutionMode },
    egressPermitted: { type: "boolean" as const, sharedPropertyType: sptEgressPermitted },
    governanceStatus: { type: "string" as const, sharedPropertyType: sptGovernanceStatus },
    createdAt: ts(),
    updatedAt: ts(),
  },
});

export const objDslArtifact = defineObject({
  apiName: "DslArtifact",
  displayName: "DSL Artifact",
  pluralDisplayName: "DSL Artifacts",
  description: "A TSX-based DSL artifact that is parsed and code-generated into Rust source for UI or scene composition.",
  primaryKeyPropertyApiName: "entityId",
  titlePropertyApiName: "entityId",
  implementsInterfaces: interfaceMapping,
  properties: {
    entityId: str(),
    sourcePath: str(),
    generatedRustPath: str(),
    parseErrorCount: int(),
    cssClassCount: int(),
    lastCompiledAt: ts(),
    repositoryAnchorId: str(),
    canonicalTargetId: str(),
    ontologyVerificationState: str(),
    validationDigest: { type: "string" as const, sharedPropertyType: sptValidationDigest },
    executionMode: { type: "string" as const, sharedPropertyType: sptExecutionMode },
    egressPermitted: { type: "boolean" as const, sharedPropertyType: sptEgressPermitted },
    governanceStatus: { type: "string" as const, sharedPropertyType: sptGovernanceStatus },
    createdAt: ts(),
    updatedAt: ts(),
  },
});

export const objUiOverlay = defineObject({
  apiName: "UiOverlay",
  displayName: "UI Overlay",
  pluralDisplayName: "UI Overlays",
  description: "An overlay UI layer rendered on top of the 3D scene using HTML-like elements with Tailwind CSS styling.",
  primaryKeyPropertyApiName: "entityId",
  titlePropertyApiName: "entityId",
  implementsInterfaces: interfaceMapping,
  properties: {
    entityId: str(),
    overlayLabel: str(),
    elementCount: int(),
    styleSheetSize: int(),
    isActive: bool(),
    lastUpdatedAt: ts(),
    repositoryAnchorId: str(),
    canonicalTargetId: str(),
    ontologyVerificationState: str(),
    validationDigest: { type: "string" as const, sharedPropertyType: sptValidationDigest },
    executionMode: { type: "string" as const, sharedPropertyType: sptExecutionMode },
    egressPermitted: { type: "boolean" as const, sharedPropertyType: sptEgressPermitted },
    governanceStatus: { type: "string" as const, sharedPropertyType: sptGovernanceStatus },
    createdAt: ts(),
    updatedAt: ts(),
  },
});

export const objTextureResource = defineObject({
  apiName: "TextureResource",
  displayName: "Texture Resource",
  pluralDisplayName: "Texture Resources",
  description: "A GPU texture resource managed by the texture state machine, tracking upload status and memory allocation.",
  primaryKeyPropertyApiName: "entityId",
  titlePropertyApiName: "entityId",
  implementsInterfaces: interfaceMapping,
  properties: {
    entityId: str(),
    textureLabel: str(),
    widthPx: int(),
    heightPx: int(),
    memoryBytes: int(),
    isUploaded: bool(),
    repositoryAnchorId: str(),
    canonicalTargetId: str(),
    ontologyVerificationState: str(),
    validationDigest: { type: "string" as const, sharedPropertyType: sptValidationDigest },
    executionMode: { type: "string" as const, sharedPropertyType: sptExecutionMode },
    egressPermitted: { type: "boolean" as const, sharedPropertyType: sptEgressPermitted },
    governanceStatus: { type: "string" as const, sharedPropertyType: sptGovernanceStatus },
    createdAt: ts(),
    updatedAt: ts(),
  },
});

export const linkPipelineBelongsToEngine = defineLink({
  apiName: "pipelineBelongsToEngine",
  one: {
    object: objRenderPipeline,
    metadata: {
      apiName: "ownedPipelines",
      displayName: "ownedPipelines",
      pluralDisplayName: "ownedPipelines",
      visibility: "NORMAL",
    },
  },
  toMany: {
    object: objEngineStateMachine,
    metadata: {
      apiName: "owningEngine",
      displayName: "owningEngine",
      pluralDisplayName: "owningEngine",
      visibility: "NORMAL",
    },
  },
  manyForeignKeyProperty: "entityId",
});

export const linkEntityInSceneGraph = defineLink({
  apiName: "entityInSceneGraph",
  one: {
    object: objSceneEntity,
    metadata: {
      apiName: "sceneEntities",
      displayName: "sceneEntities",
      pluralDisplayName: "sceneEntities",
      visibility: "NORMAL",
    },
  },
  toMany: {
    object: objEngineStateMachine,
    metadata: {
      apiName: "owningEngineRef2",
      displayName: "owningEngineRef2",
      pluralDisplayName: "owningEngineRef2",
      visibility: "NORMAL",
    },
  },
  manyForeignKeyProperty: "entityId",
});

export const linkDslGeneratesForEntity = defineLink({
  apiName: "dslGeneratesForEntity",
  one: {
    object: objDslArtifact,
    metadata: {
      apiName: "generatedEntities",
      displayName: "generatedEntities",
      pluralDisplayName: "generatedEntities",
      visibility: "NORMAL",
    },
  },
  toMany: {
    object: objSceneEntity,
    metadata: {
      apiName: "sourceArtifact",
      displayName: "sourceArtifact",
      pluralDisplayName: "sourceArtifact",
      visibility: "NORMAL",
    },
  },
  manyForeignKeyProperty: "entityId",
});

export const linkOverlayRenderedOnEngine = defineLink({
  apiName: "overlayRenderedOnEngine",
  one: {
    object: objUiOverlay,
    metadata: {
      apiName: "overlays",
      displayName: "overlays",
      pluralDisplayName: "overlays",
      visibility: "NORMAL",
    },
  },
  toMany: {
    object: objEngineStateMachine,
    metadata: {
      apiName: "hostEngine",
      displayName: "hostEngine",
      pluralDisplayName: "hostEngine",
      visibility: "NORMAL",
    },
  },
  manyForeignKeyProperty: "entityId",
});

export const linkTextureUsedByPipeline = defineLink({
  apiName: "textureUsedByPipeline",
  one: {
    object: objTextureResource,
    metadata: {
      apiName: "boundTextures",
      displayName: "boundTextures",
      pluralDisplayName: "boundTextures",
      visibility: "NORMAL",
    },
  },
  toMany: {
    object: objRenderPipeline,
    metadata: {
      apiName: "consumingPipeline",
      displayName: "consumingPipeline",
      pluralDisplayName: "consumingPipeline",
      visibility: "NORMAL",
    },
  },
  manyForeignKeyProperty: "entityId",
});

export const linkToRepositoryAnchor = defineLink({
  apiName: "hokusaiRenderingEngineToRepositoryAnchor",
  one: {
    object: extRepositoryAnchor as unknown as ObjectType,
    metadata: {
      apiName: "hokusaiRenderingEngineGovernedRecords",
      displayName: "hokusaiRenderingEngineGovernedRecords",
      pluralDisplayName: "hokusaiRenderingEngineGovernedRecords",
      visibility: "NORMAL",
    },
  },
  toMany: {
    object: objEngineStateMachine,
    metadata: {
      apiName: "repositoryAnchor",
      displayName: "repositoryAnchor",
      pluralDisplayName: "repositoryAnchor",
      visibility: "NORMAL",
    },
  },
  manyForeignKeyProperty: "repositoryAnchorId",
});

export const linkToCanonicalParent = defineLink({
  apiName: "hokusaiRenderingEngineToCanonicalParent",
  one: {
    object: extCanonicalParent as unknown as ObjectType,
    metadata: {
      apiName: "hokusaiRenderingEngineDomainItems",
      displayName: "hokusaiRenderingEngineDomainItems",
      pluralDisplayName: "hokusaiRenderingEngineDomainItems",
      visibility: "NORMAL",
    },
  },
  toMany: {
    object: objEngineStateMachine,
    metadata: {
      apiName: "canonicalDomain",
      displayName: "canonicalDomain",
      pluralDisplayName: "canonicalDomain",
      visibility: "NORMAL",
    },
  },
  manyForeignKeyProperty: "canonicalTargetId",
});

export const actionTransitionEngineState = defineCreateObjectAction({
  objectType: objEngineStateMachine,
  apiName: "transition-engine-state",
  displayName: "Transition Engine State",
  description: "Advances the engine state machine to a new state (e.g., from Initialized to Running or Running to Paused).",
  status: "active",
  parameterConfiguration: {
    entityId: reqStr(),
    stateName: reqStr(),
    currentState: reqStr(),
    transitionCount: reqInt(),
    egressPermitted: reqBool(),
    executionMode: reqChoice(["VALIDATE_ONLY", "VALIDATE_AND_EXECUTE"]),
    validationDigest: reqStr(),
    governanceStatus: reqChoice(["admitted", "passed", "recorded", "blocked"]),
    createdAt: reqTs(),
  },
});

export const actionRegisterRenderPipeline = defineCreateObjectAction({
  objectType: objRenderPipeline,
  apiName: "register-render-pipeline",
  displayName: "Register Render Pipeline",
  description: "Registers a new wgpu render pipeline with shader stages and binds it to the active GPU device.",
  status: "active",
  parameterConfiguration: {
    entityId: reqStr(),
    pipelineName: reqStr(),
    shaderStageCount: reqInt(),
    swapchainFormat: reqStr(),
    egressPermitted: reqBool(),
    executionMode: reqChoice(["VALIDATE_ONLY", "VALIDATE_AND_EXECUTE"]),
    validationDigest: reqStr(),
    governanceStatus: reqChoice(["admitted", "passed", "recorded", "blocked"]),
    createdAt: reqTs(),
  },
});

export const actionSpawnSceneEntity = defineCreateObjectAction({
  objectType: objSceneEntity,
  apiName: "spawn-scene-entity",
  displayName: "Spawn Scene Entity",
  description: "Creates a new entity in the scene graph with A-Frame components and attaches it to the engine.",
  status: "active",
  parameterConfiguration: {
    entityId: reqStr(),
    entityLabel: reqStr(),
    componentCount: reqInt(),
    transformMatrix: reqStr(),
    egressPermitted: reqBool(),
    executionMode: reqChoice(["VALIDATE_ONLY", "VALIDATE_AND_EXECUTE"]),
    validationDigest: reqStr(),
    governanceStatus: reqChoice(["admitted", "passed", "recorded", "blocked"]),
    createdAt: reqTs(),
  },
});

export const actionCompileDslArtifact = defineCreateObjectAction({
  objectType: objDslArtifact,
  apiName: "compile-dsl-artifact",
  displayName: "Compile DSL Artifact",
  description: "Parses a TSX source file and generates corresponding Rust code for scene or UI composition.",
  status: "active",
  parameterConfiguration: {
    entityId: reqStr(),
    sourcePath: reqStr(),
    generatedRustPath: reqStr(),
    parseErrorCount: reqInt(),
    egressPermitted: reqBool(),
    executionMode: reqChoice(["VALIDATE_ONLY", "VALIDATE_AND_EXECUTE"]),
    validationDigest: reqStr(),
    governanceStatus: reqChoice(["admitted", "passed", "recorded", "blocked"]),
    createdAt: reqTs(),
  },
});

export const actionUploadTextureResource = defineCreateObjectAction({
  objectType: objTextureResource,
  apiName: "upload-texture-resource",
  displayName: "Upload Texture Resource",
  description: "Transfers texture data from CPU memory to GPU memory and marks the resource as uploaded.",
  status: "active",
  parameterConfiguration: {
    entityId: reqStr(),
    textureLabel: reqStr(),
    widthPx: reqInt(),
    heightPx: reqInt(),
    egressPermitted: reqBool(),
    executionMode: reqChoice(["VALIDATE_ONLY", "VALIDATE_AND_EXECUTE"]),
    validationDigest: reqStr(),
    governanceStatus: reqChoice(["admitted", "passed", "recorded", "blocked"]),
    createdAt: reqTs(),
  },
});

export const actionToggleUiOverlay = defineCreateObjectAction({
  objectType: objUiOverlay,
  apiName: "toggle-ui-overlay",
  displayName: "Toggle UI Overlay",
  description: "Enables or disables the rendering of a UI overlay panel on top of the 3D scene.",
  status: "active",
  parameterConfiguration: {
    entityId: reqStr(),
    overlayLabel: reqStr(),
    elementCount: reqInt(),
    styleSheetSize: reqInt(),
    egressPermitted: reqBool(),
    executionMode: reqChoice(["VALIDATE_ONLY", "VALIDATE_AND_EXECUTE"]),
    validationDigest: reqStr(),
    governanceStatus: reqChoice(["admitted", "passed", "recorded", "blocked"]),
    createdAt: reqTs(),
  },
});
