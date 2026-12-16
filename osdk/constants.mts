export const REPO_FULL_NAME = "com-junkawasaki/ukiyoe" as const;
export const ONTOLOGY_RID = "ri.ontology.main.ontology.com-junkawasaki-ukiyoe-v1" as const;
export const ONTOLOGY_NAMESPACE = "com.junkawasaki.hokusairenderingengine" as const;
export const ONTOLOGY_API_NAME = "comJunkawasakiUkiyoe" as const;
export const ONTOLOGY_DISPLAY_NAME = "Hokusai Rendering Engine Ontology" as const;
export const ONTOLOGY_SUMMARY = "Ontology for the Hokusai type-safe GPU rendering engine covering state machines, render pipelines, scene graphs, DSL code generation, and UI overlay layers." as const;
export const INTERFACE_API_NAME = "gov.DomainGovernedArtifact" as const;
export const CROSS_ONTOLOGY_MODE = true as const;
export const ONTOLOGY_VERIFICATION_STATE = "hypothesis" as const;
export const CANONICAL_PARENT_OBJECT = "oac.SekaiShushuDomain" as const;
export const CANONICAL_PARENT_INTERFACE = "gov.DomainGovernedArtifact" as const;
export const IMPORTED_ONTOLOGY_REFS = ["west-manifest.governance-core (gov.DomainGovernedArtifact, gov.RepositoryAnchor)","itonami.oac.keisan.shushu (oac.SekaiShushuDomain)"] as const;
export const CROSS_ONTOLOGY_LINKS = [
  {
    "apiName": "hokusaiRenderingEngineToRepositoryAnchor",
    "fromObject": "EngineStateMachine",
    "targetObject": "gov.RepositoryAnchor",
    "targetOntology": "west-manifest.governance-core",
    "foreignKey": "repositoryAnchorId"
  },
  {
    "apiName": "hokusaiRenderingEngineToCanonicalParent",
    "fromObject": "EngineStateMachine",
    "targetObject": "oac.SekaiShushuDomain",
    "targetOntology": "itonami.oac.keisan.shushu",
    "foreignKey": "canonicalTargetId"
  }
] as const;
export const MD_DOCS_INDEXED = 2 as const;
export const SDK_PACKAGE_NAME = "@itonami/hokusai-rendering-engine-osdk/1" as const;
export const GREEN_CROSS_ADR = "ADR-2608130100" as const;
export const CREDENTIAL_CARDS_ADR = "ADR-0093" as const;
export const RESERVED_YATAVERSE_PORT = 8788 as const;

export const EXECUTION_MODES = ["VALIDATE_ONLY", "VALIDATE_AND_EXECUTE"] as const;
export type ExecutionMode = (typeof EXECUTION_MODES)[number];

export const GOVERNANCE_STATUSES = ["admitted", "passed", "recorded", "blocked"] as const;
export type GovernanceStatus = (typeof GOVERNANCE_STATUSES)[number];

export const OBJECT_TYPE_PRIMARY_KEYS = {
  "EngineStateMachine": "entityId",
  "RenderPipeline": "entityId",
  "SceneEntity": "entityId",
  "DslArtifact": "entityId",
  "UiOverlay": "entityId",
  "TextureResource": "entityId"
} as const;
export const ACTION_BINDINGS = {
  "transition-engine-state": {
    "objectType": "EngineStateMachine",
    "primaryKey": "entityId"
  },
  "register-render-pipeline": {
    "objectType": "RenderPipeline",
    "primaryKey": "entityId"
  },
  "spawn-scene-entity": {
    "objectType": "SceneEntity",
    "primaryKey": "entityId"
  },
  "compile-dsl-artifact": {
    "objectType": "DslArtifact",
    "primaryKey": "entityId"
  },
  "upload-texture-resource": {
    "objectType": "TextureResource",
    "primaryKey": "entityId"
  },
  "toggle-ui-overlay": {
    "objectType": "UiOverlay",
    "primaryKey": "entityId"
  }
} as const;
export type ActionApiName = keyof typeof ACTION_BINDINGS;
