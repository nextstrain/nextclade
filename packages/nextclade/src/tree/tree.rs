use crate::alphabet::aa::Aa;
use crate::alphabet::nuc::Nuc;
use crate::analyze::find_private_nuc_mutations::BranchMutations;
use crate::analyze::virus_properties::VirusProperties;
use crate::coord::position::{AaRefPosition, NucRefGlobalPosition};
use crate::coord::range::NucRefGlobalRange;
use crate::gene::gene::GeneStrand;
use crate::graph::edge::{Edge, GraphEdge};
use crate::graph::graph::Graph;
use crate::graph::node::{GraphNode, Node};
use crate::graph::traits::{HasDivergence, HasName};
use crate::io::fs::read_file_to_string;
use crate::io::json::json_parse;
use crate::{o, vec_of_owned};
use eyre::{Report, WrapErr, eyre};
use log::warn;
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::json;
use std::collections::BTreeMap;
use std::path::Path;
use std::slice::Iter;
use traversal::{Bft, DftPost, DftPre};
use validator::Validate;

#[derive(Clone, schemars::JsonSchema, Debug)]
pub struct AuspiceGraphEdgePayload; // Edge payload is empty. Branch attributes are currently stored on nodes.

impl AuspiceGraphEdgePayload {
  pub const fn new() -> Self {
    Self {}
  }
}

impl<'de> Deserialize<'de> for AuspiceGraphEdgePayload {
  fn deserialize<D: Deserializer<'de>>(_deserializer: D) -> Result<Self, D::Error> {
    Ok(AuspiceGraphEdgePayload)
  }
}

impl Serialize for AuspiceGraphEdgePayload {
  fn serialize<Ser>(&self, serializer: Ser) -> Result<Ser::Ok, Ser::Error>
  where
    Ser: Serializer,
  {
    serializer.serialize_none()
  }
}

impl GraphEdge for AuspiceGraphEdgePayload {}

pub type AuspiceGraphNode = Node<AuspiceGraphNodePayload>;
pub type AuspiceGraphEdge = Edge<AuspiceGraphNodePayload>;

#[derive(Debug, Clone, Default)]
pub struct GraphTempData {
  pub max_divergence: f64,
  pub divergence_units: DivergenceUnits,
  pub other: serde_json::Value,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct AuspiceGraphMeta {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub auspice_tree_version: Option<String>,

  pub meta: AuspiceTreeMeta,

  #[serde(skip)]
  #[serde(default)]
  pub tmp: GraphTempData,

  #[serde(flatten)]
  pub other: serde_json::Value,
}

pub type AuspiceGraph = Graph<AuspiceGraphNodePayload, AuspiceGraphEdgePayload, AuspiceGraphMeta>;

/// String-valued node attribute in Auspice JSON tree format. Wraps a string value with optional extra properties.
#[derive(Clone, Serialize, Deserialize, schemars::JsonSchema, Validate, Debug)]
pub struct TreeNodeAttr {
  /// Attribute value
  pub value: String,

  #[serde(flatten)]
  pub other: serde_json::Value,
}

impl TreeNodeAttr {
  pub fn new(value: &str) -> Self {
    Self {
      value: value.to_owned(),
      other: serde_json::Value::default(),
    }
  }
}

/// Float-valued node attribute in Auspice JSON tree format. Wraps a numeric value with optional extra properties.
#[derive(Clone, Serialize, Deserialize, schemars::JsonSchema, Validate, Debug)]
pub struct TreeNodeAttrF64 {
  /// Attribute value
  pub value: f64,

  #[serde(flatten)]
  pub other: serde_json::Value,
}

impl TreeNodeAttrF64 {
  pub fn new(value: f64) -> Self {
    Self {
      value,
      other: serde_json::Value::default(),
    }
  }
}

/// Labels displayed on tree branches in Auspice visualization.
#[derive(Clone, Default, Eq, PartialEq, Serialize, Deserialize, schemars::JsonSchema, Validate, Debug)]
pub struct TreeBranchAttrsLabels {
  /// Amino acid mutation label text
  #[serde(skip_serializing_if = "Option::is_none")]
  pub aa: Option<String>,

  /// Clade assignment label text
  #[serde(skip_serializing_if = "Option::is_none")]
  pub clade: Option<String>,

  #[serde(flatten)]
  pub other: serde_json::Value,
}

/// Attributes on the branch leading to a tree node, including mutations and display labels.
#[derive(Clone, Default, Eq, PartialEq, Serialize, Deserialize, schemars::JsonSchema, Validate, Debug)]
pub struct TreeBranchAttrs {
  /// Mutations on this branch, keyed by gene name (or "nuc" for nucleotide mutations). Values are mutation strings in `<ref><pos><alt>` format.
  pub mutations: BTreeMap<String, Vec<String>>,

  /// Display labels for this branch (clade assignment, amino acid changes)
  #[serde(skip_serializing_if = "Option::is_none")]
  pub labels: Option<TreeBranchAttrsLabels>,

  #[serde(flatten)]
  pub other: serde_json::Value,
}

impl TreeBranchAttrs {
  #[inline]
  pub fn is_default(&self) -> bool {
    self == &Self::default()
  }
}

/// Attributes associated with a node in the Auspice phylogenetic tree.
#[derive(Clone, Default, Serialize, Deserialize, schemars::JsonSchema, Validate, Debug)]
pub struct TreeNodeAttrs {
  /// Divergence from the root node (number of substitutions or substitutions per site)
  #[serde(skip_serializing_if = "Option::is_none")]
  pub div: Option<f64>,

  /// Clade assignment for this node
  #[serde(skip_serializing_if = "Option::is_none")]
  pub clade_membership: Option<TreeNodeAttr>,

  /// Whether the node is "New" (placed by Nextclade) or from the reference tree
  #[serde(skip_serializing_if = "Option::is_none")]
  #[serde(rename = "Node type")]
  pub node_type: Option<TreeNodeAttr>,

  /// Geographic region of the sample
  #[serde(skip_serializing_if = "Option::is_none")]
  pub region: Option<TreeNodeAttr>,

  /// Country of the sample
  #[serde(skip_serializing_if = "Option::is_none")]
  pub country: Option<TreeNodeAttr>,

  /// Administrative division within a country
  #[serde(skip_serializing_if = "Option::is_none")]
  pub division: Option<TreeNodeAttr>,

  /// Log-likelihood prior for phylogenetic placement at this node
  #[serde(skip_serializing_if = "Option::is_none")]
  pub placement_prior: Option<TreeNodeAttrF64>,

  /// Alignment range summary for placed sequences
  #[serde(skip_serializing_if = "Option::is_none")]
  #[serde(rename = "Alignment")]
  pub alignment: Option<TreeNodeAttr>,

  /// Summary of missing (N) positions for placed sequences
  #[serde(skip_serializing_if = "Option::is_none")]
  #[serde(rename = "Missing")]
  pub missing: Option<TreeNodeAttr>,

  /// Summary of gap (deletion) positions for placed sequences
  #[serde(skip_serializing_if = "Option::is_none")]
  #[serde(rename = "Gaps")]
  pub gaps: Option<TreeNodeAttr>,

  /// Summary of non-ACGTN nucleotide positions for placed sequences
  #[serde(skip_serializing_if = "Option::is_none")]
  #[serde(rename = "Non-ACGTNs")]
  pub non_acgtns: Option<TreeNodeAttr>,

  /// Whether any PCR primer binding sites have mutations
  #[serde(skip_serializing_if = "Option::is_none")]
  #[serde(rename = "Has PCR primer changes")]
  pub has_pcr_primer_changes: Option<TreeNodeAttr>,

  /// Details of mutations in PCR primer binding sites
  #[serde(skip_serializing_if = "Option::is_none")]
  #[serde(rename = "PCR primer changes")]
  pub pcr_primer_changes: Option<TreeNodeAttr>,

  /// Overall quality control status for placed sequences
  #[serde(skip_serializing_if = "Option::is_none")]
  #[serde(rename = "QC Status")]
  pub qc_status: Option<TreeNodeAttr>,

  /// Coding sequences (CDSes) not found in the query sequence
  #[serde(skip_serializing_if = "Option::is_none")]
  #[serde(rename = "Missing genes")]
  pub missing_cdses: Option<TreeNodeAttr>,

  #[serde(flatten)]
  pub other: serde_json::Value,
}

impl TreeNodeAttrs {
  /// Return the `value` of the attribute `key`, for the typed attributes (such as `country` or `Node type`) and the
  /// other attributes alike
  pub fn attr_value(&self, key: &str) -> Result<Option<serde_json::Value>, Report> {
    let attrs = serde_json::to_value(self).wrap_err("When serializing node attributes")?;
    Ok(attrs.get(key).and_then(|attr| attr.get("value")).cloned())
  }
}

/// Temporary data internal to Nextclade.
/// It is not serialized or deserialized, but is added during preprocessing step and then used for internal calculations
#[derive(Clone, Debug, Default)]
pub struct TreeNodeTempData {
  pub child_visit: usize,
  pub substitutions: BTreeMap<NucRefGlobalPosition, Nuc>,
  pub mutations: BTreeMap<NucRefGlobalPosition, Nuc>,
  pub private_mutations: BranchMutations,
  pub aa_substitutions: BTreeMap<String, BTreeMap<AaRefPosition, Aa>>,
  pub aa_mutations: BTreeMap<String, BTreeMap<AaRefPosition, Aa>>,
}

/// Data payload for a node in the phylogenetic reference tree graph.
#[derive(Clone, Default, Serialize, Deserialize, schemars::JsonSchema, Validate, Debug)]
pub struct AuspiceGraphNodePayload {
  /// Node name (internal node identifier or sequence accession)
  pub name: String,

  /// Mutations and labels on the branch leading to this node
  #[serde(default, skip_serializing_if = "TreeBranchAttrs::is_default")]
  pub branch_attrs: TreeBranchAttrs,

  /// Attributes associated with this node (clade, divergence, geographic info, QC)
  pub node_attrs: TreeNodeAttrs,

  #[serde(skip)]
  #[serde(default)]
  pub tmp: TreeNodeTempData,

  #[serde(flatten)]
  pub other: serde_json::Value,
}

impl From<AuspiceTreeNode> for AuspiceGraphNodePayload {
  fn from(node: AuspiceTreeNode) -> Self {
    Self {
      name: node.name,
      branch_attrs: node.branch_attrs,
      node_attrs: node.node_attrs,
      tmp: TreeNodeTempData::default(),
      other: serde_json::Value::default(),
    }
  }
}

impl From<&AuspiceTreeNode> for AuspiceGraphNodePayload {
  fn from(node: &AuspiceTreeNode) -> Self {
    Self {
      name: node.name.clone(),
      branch_attrs: node.branch_attrs.clone(),
      node_attrs: node.node_attrs.clone(),
      tmp: TreeNodeTempData::default(),
      other: serde_json::Value::default(),
    }
  }
}

impl AuspiceGraphNodePayload {
  pub fn new(name: impl AsRef<str>) -> Self {
    Self {
      name: name.as_ref().to_owned(),
      ..Self::default()
    }
  }

  /// Extracts clade of the node
  pub fn clade(&self) -> Option<String> {
    self
      .node_attrs
      .clade_membership
      .as_ref()
      .map(|clade_membership| clade_membership.value.clone())
  }

  /// Extracts clade-like node attribute, given its name
  pub fn get_clade_node_attr(&self, key: impl AsRef<str>) -> Option<&str> {
    let val = self
      .node_attrs
      .other
      .get(key.as_ref())
      .and_then(|val| val.get("value"))?;
    val.as_str()
  }

  /// Sets clade-like node attribute
  pub fn set_clade_node_attr(&mut self, key: impl AsRef<str>, value: impl AsRef<str>) {
    self.node_attrs.other[key.as_ref()] = json!({ "value": value.as_ref() });
  }

  /// Extracts clade-like node attributes, given a list of key descriptions
  pub fn get_clade_node_attrs(&self, clade_node_attr_descs: &[CladeNodeAttrKeyDesc]) -> BTreeMap<String, String> {
    clade_node_attr_descs
      .iter()
      .filter_map(|key| {
        let val = self.get_clade_node_attr(&key.name);
        val.map(|val| (key.name.clone(), val.to_owned()))
      })
      .collect()
  }

  /// Sets clade-like node attributes. Inserts if key does not exist and overwrites existing.
  pub fn set_clade_node_attrs(&mut self, attrs: BTreeMap<String, String>) {
    for (key, val) in attrs {
      self.set_clade_node_attr(key, val);
    }
  }
}

impl GraphNode for AuspiceGraphNodePayload {}

impl HasDivergence for AuspiceGraphNodePayload {
  fn divergence(&self) -> f64 {
    self.node_attrs.div.unwrap_or_default()
  }
}

impl HasName for AuspiceGraphNodePayload {
  fn name(&self) -> &str {
    &self.name
  }
}

#[derive(Clone, Serialize, Deserialize, schemars::JsonSchema, Validate, Debug)]
pub struct AuspiceTreeNode {
  pub name: String,

  #[serde(default, skip_serializing_if = "TreeBranchAttrs::is_default")]
  pub branch_attrs: TreeBranchAttrs,

  pub node_attrs: TreeNodeAttrs,

  #[serde(skip_serializing_if = "Vec::is_empty")]
  #[serde(default)]
  pub children: Vec<AuspiceTreeNode>,

  #[serde(flatten)]
  pub other: serde_json::Value,
}

impl AuspiceTreeNode {
  pub fn from_graph_node_payload(node: &AuspiceGraphNodePayload, children: Vec<AuspiceTreeNode>) -> Self {
    Self {
      name: node.name.clone(),
      branch_attrs: node.branch_attrs.clone(),
      node_attrs: node.node_attrs.clone(),
      children,
      other: serde_json::Value::default(),
    }
  }
}

/// Description of a clade-like node attribute
#[derive(Clone, Serialize, Deserialize, Eq, PartialEq, schemars::JsonSchema, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CladeNodeAttrKeyDesc {
  /// Machine-readable identifier, must match the key used in node_attrs on tree nodes
  pub name: String,
  /// Label shown in the results-table column header and in the "Relative to" dropdown (as "'<label>' founder")
  pub display_name: String,
  /// Tooltip text describing the attribute
  #[serde(skip_serializing_if = "Option::is_none")]
  pub description: Option<String>,
  /// Hide this attribute's column from the Nextclade Web results table (it is still computed and written to outputs)
  #[serde(default)]
  pub hide_in_web: bool,
  /// If true, this attribute gets no "founder" entry in the "Relative to" dropdown and no `founderMuts` output.
  /// Set it for labels that are not phylogenetically nested (e.g. free-form annotations), where an ancestor founder is not meaningful.
  #[serde(default)]
  pub skip_as_reference: bool,
  #[serde(flatten)]
  pub other: serde_json::Value,
}

/// Algorithm for searching reference tree nodes in the "Relative to" feature.
#[derive(Clone, Debug, Default, Serialize, Deserialize, Copy, Eq, PartialEq, schemars::JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum AuspiceNodeSearchAlgo {
  /// Walk from the sample's placement toward the root and stop at the first (nearest) matching node.
  /// Use to compare against the closest matching ancestor.
  AncestorNearest,
  /// Walk from the sample's placement toward the root and keep the last (deepest, closest to root) matching node.
  /// Use to compare against the origin of a lineage the sample belongs to.
  AncestorEarliest,
  /// Scan the whole tree and take the first matching node, regardless of ancestry.
  /// Use for a fixed node such as a named reference strain. This is the default.
  #[default]
  Full,
}

/// Criterion for matching a reference tree node, with a specified search algorithm.
#[derive(Clone, Default, Serialize, Deserialize, Eq, PartialEq, schemars::JsonSchema, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AuspiceRefNodeCriterion {
  /// How to locate the node: `full` scans the whole tree (use for a fixed strain), `ancestor-nearest` and
  /// `ancestor-earliest` walk from the sample toward the root. Defaults to `full`.
  #[serde(default)]
  pub search_algo: AuspiceNodeSearchAlgo,

  /// Node matching conditions (name, clade, clade-like attributes)
  #[serde(flatten)]
  pub criterion: AuspiceNodeCriterion,
}

impl AuspiceRefNodeCriterion {
  pub fn is_empty(&self) -> bool {
    self == &Self::default()
  }
}

/// Conditions for matching a tree node by name, clade, or clade-like attributes.
/// A node matches if any one of the specified conditions matches.
#[derive(Clone, Default, Serialize, Deserialize, Eq, PartialEq, schemars::JsonSchema, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AuspiceNodeCriterion {
  /// Match a node whose name is one of these (any one matches). Used when locating a node (in `node`);
  /// ignored in query conditions (`qry`), where the sample's placement node name is not meaningful.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub name: Vec<String>,

  /// Match by clade, any one matches. In `node` this is the candidate node's clade; in `qry` it is the
  /// clade of the sample's nearest node on the reference tree.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub clade: Vec<String>,

  /// Match by clade-like attributes, e.g. `{ "lineage": ["BA.2", "BA.2.86"] }`. All listed keys must be
  /// present, and each key matches if any one of its values matches.
  #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
  pub clade_node_attrs: BTreeMap<String, Vec<String>>,

  #[serde(flatten)]
  pub other: serde_json::Value,
}

impl AuspiceNodeCriterion {
  pub fn is_empty(&self) -> bool {
    self == &Self::default()
  }
}

/// Search criteria pairing query sequence conditions with reference node conditions.
#[derive(Clone, Serialize, Deserialize, Eq, PartialEq, schemars::JsonSchema, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AuspiceRefNodeSearchCriteria {
  /// Which samples this criterion applies to, matched against each sample's nearest node on the reference tree.
  /// Leave empty to apply to all samples. Only `clade` and `cladeNodeAttrs` are used here (`name` is ignored).
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub qry: Vec<AuspiceNodeCriterion>,

  /// How to find the reference node to compare against: match by `name`, `clade`, or `cladeNodeAttrs`, using `searchAlgo`.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub node: Vec<AuspiceRefNodeCriterion>,

  #[serde(flatten)]
  pub other: serde_json::Value,
}

/// Describes criteria for selecting a reference node for the "Relative to" feature.
/// Each entry corresponds to one custom option in the "Relative to" dropdown and a set of
/// `relativeMutations['<name>']` columns in the CSV/TSV outputs.
#[derive(Clone, Serialize, Deserialize, Eq, PartialEq, schemars::JsonSchema, Debug)]
#[serde(rename_all = "camelCase")]
#[schemars(example = "AuspiceRefNodeSearchDesc::example")]
pub struct AuspiceRefNodeSearchDesc {
  /// Unique id for this entry. Use it as the value of `default`, and it becomes the key in the
  /// `relativeMutations['<name>']` output columns. It does not need to match any node name.
  pub name: String,

  /// Label shown in the "Relative to" dropdown. Falls back to `name` if omitted.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub display_name: Option<String>,

  /// Tooltip shown under the dropdown label.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub description: Option<String>,

  /// One or more criteria, evaluated in order; the first whose `qry` matches the sample and whose `node`
  /// is found on the tree wins. Use several to compare different samples against different nodes
  /// (for example, one reference node per clade).
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub criteria: Vec<AuspiceRefNodeSearchCriteria>,

  #[serde(flatten)]
  pub other: serde_json::Value,
}

/// Display name and description overrides for a built-in reference node type.
#[derive(Clone, Default, Serialize, Deserialize, Eq, PartialEq, schemars::JsonSchema, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AuspiceRefNodeBuiltinConfig {
  /// Replacement dropdown label. Omit to keep the built-in default.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub display_name: Option<String>,

  /// Replacement tooltip. Omit to keep the built-in default.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub description: Option<String>,
}

/// Label and tooltip overrides for the three always-present "Relative to" entries, keyed by their special ids.
/// These same ids (`__root__`, `__parent__`, `__clade_founder__`) can also be used as the value of `default`.
/// Overriding here only changes how an entry is labeled; it never changes what it compares against.
#[derive(Clone, Default, Serialize, Deserialize, Eq, PartialEq, schemars::JsonSchema, Debug)]
pub struct AuspiceRefNodeBuiltinsConfig {
  /// The reference-sequence entry, id `__root__`: the alignment reference and tree root that mutations are
  /// called against by default. Default label "Reference", tooltip "Reference sequence".
  #[serde(skip_serializing_if = "Option::is_none")]
  #[serde(rename = "__root__")]
  pub root: Option<AuspiceRefNodeBuiltinConfig>,

  /// The nearest-node entry, id `__parent__`: shows private mutations relative to the sample's nearest node
  /// on the reference tree. Default label "Parent", tooltip "Nearest node on reference tree".
  #[serde(skip_serializing_if = "Option::is_none")]
  #[serde(rename = "__parent__")]
  pub parent: Option<AuspiceRefNodeBuiltinConfig>,

  /// The clade-founder entry, id `__clade_founder__`: shows mutations since the founder of the sample's clade.
  /// Default label "Clade founder", tooltip "Earliest ancestor node with the same clade on reference tree".
  #[serde(skip_serializing_if = "Option::is_none")]
  #[serde(rename = "__clade_founder__")]
  pub clade_founder: Option<AuspiceRefNodeBuiltinConfig>,

  #[serde(flatten)]
  pub other: serde_json::Value,
}

impl AuspiceRefNodeSearchDesc {
  pub fn display_name_or_name(&self) -> &str {
    self.display_name.as_ref().unwrap_or(&self.name)
  }

  pub fn example() -> Self {
    Self {
      name: o!("Vaccine strain"),
      display_name: Some(o!("Vaccine strain (JN.1)")),
      description: Some(o!("Show mutations relative to the recommended vaccine strain")),
      criteria: vec![AuspiceRefNodeSearchCriteria {
        qry: vec![AuspiceNodeCriterion {
          name: vec![],
          clade: vec_of_owned!["24A", "24B", "24C"],
          clade_node_attrs: BTreeMap::new(),
          other: json!({}),
        }],
        node: vec![AuspiceRefNodeCriterion {
          search_algo: AuspiceNodeSearchAlgo::Full,
          criterion: AuspiceNodeCriterion {
            name: vec_of_owned!["JN.1"],
            clade: vec![],
            clade_node_attrs: BTreeMap::new(),
            other: json!({}),
          },
        }],
        other: json!({}),
      }],
      other: json!({}),
    }
  }
}

/// Configuration for the "Relative to" feature, placed under `.meta.extensions.nextclade.ref_nodes`
/// in the reference tree. It controls which nodes the mutations can be shown relative to.
///
/// Every dropdown entry has an id, used by `default` and in the outputs:
/// the built-ins `__root__` (reference sequence), `__parent__` (nearest node) and `__clade_founder__`
/// (clade founder); one `__founder_of_<attribute>__` per clade-like attribute (see `clade_node_attrs`);
/// and one per custom `search` entry, referred to by its `name`.
#[derive(Clone, Default, Serialize, Deserialize, Eq, PartialEq, schemars::JsonSchema, Debug)]
#[serde(rename_all = "camelCase")]
#[schemars(example = "AuspiceRefNodesDesc::example")]
pub struct AuspiceRefNodesDesc {
  /// Entry pre-selected in the "Relative to" dropdown. Must be one of the `search[].name` values or a
  /// built-in id: `__root__` (reference sequence, the default), `__parent__` (nearest node), or
  /// `__clade_founder__` (clade founder). Any other value is ignored and falls back to `__root__`.
  /// Attribute founder entries (`__founder_of_<attribute>__`) cannot be used here.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub default: Option<String>,

  /// Custom reference nodes to compare against. Each entry adds one option to the "Relative to" dropdown
  /// (and a set of `relativeMutations['<name>']` output columns), located on the reference tree via its `criteria`.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub search: Vec<AuspiceRefNodeSearchDesc>,

  /// Optional label and tooltip overrides for the three built-in entries (`__root__`, `__parent__`,
  /// `__clade_founder__`). Display-only; omit to keep the defaults.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub builtins: Option<AuspiceRefNodeBuiltinsConfig>,

  /// Optional ordering and hiding of entries in the Nextclade Web "Relative to" dropdown. This is a display
  /// setting for the web app only: it does not change alignment, mutation calling, the CSV/TSV/JSON outputs, or
  /// the CLI. Omit to keep the default order. See `AuspiceRefNodesOrder`.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub order: Option<AuspiceRefNodesOrder>,

  #[serde(flatten)]
  pub other: serde_json::Value,
}

impl AuspiceRefNodesDesc {
  pub fn is_empty(&self) -> bool {
    self == &Self::default()
  }

  pub fn example() -> Self {
    Self {
      default: Some(o!("Vaccine strain")),
      search: vec![AuspiceRefNodeSearchDesc::example()],
      builtins: Some(AuspiceRefNodeBuiltinsConfig {
        root: Some(AuspiceRefNodeBuiltinConfig {
          display_name: Some(o!("Reference")),
          description: Some(o!("Reference sequence")),
        }),
        parent: None,
        clade_founder: None,
        other: json!({}),
      }),
      order: Some(AuspiceRefNodesOrder {
        entries: vec_of_owned!["Vaccine strain", "__root__", "__attr_founders__"],
        others: RefNodesOrderOthers::Hide,
      }),
      other: json!({}),
    }
  }
}

/// Ordering and visibility of entries in the Nextclade Web "Relative to" dropdown, under
/// `.meta.extensions.nextclade.ref_nodes.order`. This is a web display setting only: `others: "hide"` removes an
/// entry from the dropdown, not from the CSV/TSV/JSON outputs, and the CLI never reads this field. To remove an
/// entry from the outputs and computation entirely, use `skipAsReference` on a clade-like attribute (drops its
/// founder everywhere) or leave a custom node out of `search`.
///
/// Each string in `entries` is an entry id: a built-in (`__root__`, `__parent__`, `__clade_founder__`), a custom
/// `search` entry's `name`, or the group token `__attr_founders__`. `__attr_founders__` expands in place to all
/// per-attribute founder entries (one per clade-like attribute; see `clade_node_attrs`). Attribute founders are
/// positioned only through this token: an individual `__founder_of_<attribute>__` id written in `entries` is not
/// recognized and is ignored. An id that names no entry (for example a `search` name absent from the tree) is
/// also ignored. Each entry appears at most once, in the order it is first placed.
#[derive(Clone, Default, Serialize, Deserialize, Eq, PartialEq, schemars::JsonSchema, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AuspiceRefNodesOrder {
  /// Entry ids in the order they should appear, top to bottom. Ids not listed are handled per `others`.
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub entries: Vec<String>,

  /// What to do with entries not named in `entries`: keep them (append in default order) or hide them from the
  /// dropdown. Defaults to `keep`.
  #[serde(default)]
  pub others: RefNodesOrderOthers,
}

/// Disposition of "Relative to" dropdown entries not named in the `order.entries` list.
#[derive(Clone, Copy, Default, Serialize, Deserialize, Eq, PartialEq, schemars::JsonSchema, Debug)]
#[serde(rename_all = "camelCase")]
pub enum RefNodesOrderOthers {
  /// Append unlisted entries after the listed ones, in the default order. This is the default.
  #[default]
  Keep,
  /// Remove unlisted entries from the dropdown (whitelist mode: only listed entries are shown).
  Hide,
}

/// Nextclade extensions to Auspice JSON format.
/// See also: https://github.com/nextstrain/augur/blob/master/augur/data/schema-export-v2.json
#[derive(Clone, Default, Eq, PartialEq, Serialize, Deserialize, schemars::JsonSchema, Validate, Debug)]
pub struct AuspiceMetaExtensionsNextclade {
  /// Descriptions of clade-like node attributes (lineages, variants, etc.) present on tree nodes
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub clade_node_attrs: Vec<CladeNodeAttrKeyDesc>,

  /// Genomic ranges excluded from phylogenetic placement scoring
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub placement_mask_ranges: Vec<NucRefGlobalRange>,

  /// Configuration for the "Relative to" reference node search feature
  #[serde(default, skip_serializing_if = "AuspiceRefNodesDesc::is_empty")]
  pub ref_nodes: AuspiceRefNodesDesc,

  /// Embedded pathogen configuration (pathogen.json content)
  #[serde(skip_serializing_if = "Option::is_none")]
  pub pathogen: Option<VirusProperties>,

  #[serde(flatten)]
  pub other: serde_json::Value,
}

impl AuspiceMetaExtensionsNextclade {
  pub fn is_empty(&self) -> bool {
    self == &Self::default()
  }
}

/// Nextclade extensions to Auspice JSON format
/// See also: https://github.com/nextstrain/augur/blob/master/augur/data/schema-export-v2.json
#[derive(Clone, Default, Serialize, Deserialize, Eq, PartialEq, schemars::JsonSchema, Validate, Debug)]
pub struct AuspiceMetaExtensions {
  #[serde(default, skip_serializing_if = "AuspiceMetaExtensionsNextclade::is_empty")]
  pub nextclade: AuspiceMetaExtensionsNextclade,

  #[serde(flatten)]
  pub other: serde_json::Value,
}

impl AuspiceMetaExtensions {
  pub fn is_empty(&self) -> bool {
    self == &Self::default()
  }
}

#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(untagged)]
pub enum ScaleKey {
  Num(f64),
  Str(String),
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, schemars::JsonSchema, Validate)]
pub struct AuspiceColoring {
  #[serde(rename = "type")]
  pub type_: String,

  pub key: String,

  pub title: String,

  #[serde(skip_serializing_if = "Vec::is_empty")]
  #[serde(default)]
  pub scale: Vec<(ScaleKey, String)>,

  #[serde(flatten)]
  pub other: serde_json::Value,
}

#[derive(Clone, Default, Serialize, Deserialize, Eq, PartialEq, schemars::JsonSchema, Validate, Debug)]
pub struct AuspiceDisplayDefaults {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub branch_label: Option<String>,

  #[serde(skip_serializing_if = "Option::is_none")]
  pub color_by: Option<String>,

  #[serde(skip_serializing_if = "Option::is_none")]
  pub distance_measure: Option<String>,

  /// Node attribute that Auspice shows as the label of each tip
  #[serde(skip_serializing_if = "Option::is_none")]
  pub tip_label: Option<String>,

  #[serde(flatten)]
  pub other: serde_json::Value,
}

impl AuspiceDisplayDefaults {
  pub fn is_empty(&self) -> bool {
    self == &Self::default()
  }
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuspiceGenomeAnnotationNuc {
  pub start: isize,

  pub end: isize,

  #[serde(default)]
  pub strand: GeneStrand,

  #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
  pub r#type: Option<String>,

  #[serde(flatten)]
  pub other: serde_json::Value,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StartEnd {
  pub start: isize,
  pub end: isize,

  #[serde(flatten)]
  pub other: serde_json::Value,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Segments {
  OneSegment(StartEnd),
  MultipleSegments {
    segments: Vec<StartEnd>,

    #[serde(flatten)]
    other: serde_json::Value,
  },
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuspiceGenomeAnnotationCds {
  #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
  pub r#type: Option<String>,

  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub gene: Option<String>,

  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub color: Option<String>,

  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub display_name: Option<String>,

  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub description: Option<String>,

  #[serde(default)]
  pub strand: GeneStrand,

  #[serde(flatten)]
  pub segments: Segments,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AuspiceGenomeAnnotations {
  pub nuc: AuspiceGenomeAnnotationNuc,

  #[serde(flatten)]
  pub cdses: BTreeMap<String, AuspiceGenomeAnnotationCds>,

  #[serde(flatten)]
  pub other: serde_json::Value,
}

impl AuspiceGenomeAnnotations {
  pub fn from_tree_json_str(content: impl AsRef<str>) -> Result<Self, Report> {
    let content = content.as_ref();
    let tree = AuspiceTree::from_str(content)?;
    tree
      .meta
      .genome_annotations
      .ok_or_else(|| eyre!("Auspice JSON does not contain `.genome_annotations` field, but required"))
  }
}

#[derive(Clone, Default, Serialize, Deserialize, schemars::JsonSchema, Validate, Debug)]
pub struct AuspiceTreeMeta {
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub title: Option<String>,

  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub description: Option<String>,

  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub updated: Option<String>,

  #[serde(skip_serializing_if = "Option::is_none")]
  pub genome_annotations: Option<AuspiceGenomeAnnotations>,

  #[serde(default, skip_serializing_if = "AuspiceMetaExtensions::is_empty")]
  pub extensions: AuspiceMetaExtensions,

  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub colorings: Vec<AuspiceColoring>,

  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub panels: Vec<String>,

  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub filters: Vec<String>,

  #[serde(default, skip_serializing_if = "AuspiceDisplayDefaults::is_empty")]
  pub display_defaults: AuspiceDisplayDefaults,

  #[serde(skip_serializing_if = "Option::is_none")]
  pub geo_resolutions: Option<serde_json::Value>,

  #[serde(flatten)]
  pub other: serde_json::Value,
}

impl AuspiceTreeMeta {
  const fn extensions_nextclade(&self) -> &AuspiceMetaExtensionsNextclade {
    &self.extensions.nextclade
  }

  /// Extract placement masks
  pub const fn placement_mask_ranges(&self) -> &[NucRefGlobalRange] {
    self.extensions_nextclade().placement_mask_ranges.as_slice()
  }

  /// Extract a list of descriptions of clade-like node attributes.
  /// These tell what additional entries to expect in node attributes (`node_attr`) of nodes.
  pub const fn clade_node_attr_descs(&self) -> &[CladeNodeAttrKeyDesc] {
    self.extensions_nextclade().clade_node_attrs.as_slice()
  }

  pub const fn reference_nodes(&self) -> &AuspiceRefNodesDesc {
    &self.extensions_nextclade().ref_nodes
  }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, Eq, PartialEq, Default)]
pub enum DivergenceUnits {
  NumSubstitutionsPerYearPerSite,
  #[default]
  NumSubstitutionsPerYear,
}

impl DivergenceUnits {
  ///
  /// Guesses the unit of measurement of divergence, based on the greatest value of divergence on the tree
  ///
  pub fn guess_from_max_divergence(max_divergence: f64) -> DivergenceUnits {
    // FIXME: This should be fixed upstream in augur & auspice, but it is hard to do without breaking Auspice JSON v2 format.
    // Taken from: https://github.com/nextstrain/auspice/blob/6a2d0f276fccf05bfc7084608bb0010a79086c83/src/components/tree/phyloTree/renderers.js#L376
    // A quote from there:
    //  > Prior to Jan 2020, the divergence measure was always "subs per site per year"
    //  > however certain datasets changed this to "subs per year" across entire sequence.
    //  > This distinction is not set in the JSON, so in order to correctly display the rate
    //  > we will "guess" this here. A future augur update will export this in a JSON key,
    //  > removing the need to guess
    //
    // HACK: Arbitrary threshold to make a guess
    const HACK_MAX_DIVERGENCE_THRESHOLD: f64 = 5.0;
    if max_divergence <= HACK_MAX_DIVERGENCE_THRESHOLD {
      DivergenceUnits::NumSubstitutionsPerYearPerSite
    } else {
      DivergenceUnits::NumSubstitutionsPerYear
    }
  }
}

#[derive(Clone, Serialize, Deserialize, schemars::JsonSchema, Validate, Debug)]
pub struct AuspiceTree {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub version: Option<String>,

  pub meta: AuspiceTreeMeta,

  pub tree: AuspiceTreeNode,

  #[serde(skip_serializing_if = "Option::is_none")]
  pub root_sequence: Option<BTreeMap<String, String>>,

  #[serde(flatten)]
  pub other: serde_json::Value,
}

pub type AuspiceTreeNodeIter<'a> = Iter<'a, AuspiceTreeNode>;

pub type AuspiceTreeNodeIterFn<'a> = fn(&'a AuspiceTreeNode) -> AuspiceTreeNodeIter<'_>;

impl AuspiceTree {
  pub fn from_path(filepath: impl AsRef<Path>) -> Result<Self, Report> {
    let filepath = filepath.as_ref();
    let data = read_file_to_string(filepath).wrap_err("When reading Auspice Tree JSON")?;
    Self::from_str(data).wrap_err_with(|| format!("When parsing Auspice Tree JSON file {}", filepath.display()))
  }

  pub fn from_str(s: impl AsRef<str>) -> Result<Self, Report> {
    json_parse(s).wrap_err("When parsing Auspice Tree JSON contents")
  }

  pub fn to_string_pretty(&self) -> Result<String, Report> {
    let mut tree_str = serde_json::to_string_pretty(self)?;
    tree_str += "\n";
    Ok(tree_str)
  }

  /// Returns iterator for breadth-first tree traversal
  pub fn iter_breadth_first<'a>(
    &'a self,
  ) -> Bft<'a, AuspiceTreeNode, AuspiceTreeNodeIterFn<'a>, AuspiceTreeNodeIter<'a>> {
    Bft::new(&self.tree, |node: &'a AuspiceTreeNode| node.children.iter())
  }

  /// Returns iterator for depth-first pre-order tree traversal
  pub fn iter_depth_first_preorder<'a>(
    &'a self,
  ) -> DftPre<'a, AuspiceTreeNode, AuspiceTreeNodeIterFn<'a>, AuspiceTreeNodeIter<'a>> {
    DftPre::new(&self.tree, |node: &'a AuspiceTreeNode| node.children.iter())
  }

  /// Returns iterator for depth-first post-order tree traversal
  pub fn iter_depth_first_postorder<'a>(
    &'a self,
  ) -> DftPost<'a, AuspiceTreeNode, AuspiceTreeNodeIterFn<'a>, AuspiceTreeNodeIter<'a>> {
    DftPost::new(&self.tree, |node: &'a AuspiceTreeNode| node.children.iter())
  }

  fn map_nodes_rec(index: usize, node: &AuspiceTreeNode, action: fn((usize, &AuspiceTreeNode))) {
    action((index, node));
    for child in &node.children {
      Self::map_nodes_rec(index + 1, child, action);
    }
  }

  /// Iterates over nodes and applies a function to each. Immutable version.
  pub fn map_nodes(&self, action: fn((usize, &AuspiceTreeNode))) {
    Self::map_nodes_rec(0, &self.tree, action);
  }

  fn map_nodes_mut_rec(index: usize, node: &mut AuspiceTreeNode, action: fn((usize, &mut AuspiceTreeNode))) {
    action((index, node));
    for child in &mut node.children {
      Self::map_nodes_mut_rec(index + 1, child, action);
    }
  }

  /// Iterates over nodes and applies a function to each. Mutable version.
  pub fn map_nodes_mut(&mut self, action: fn((usize, &mut AuspiceTreeNode))) {
    Self::map_nodes_mut_rec(0, &mut self.tree, action);
  }

  pub fn root_sequence(&self) -> Option<&str> {
    self
      .root_sequence
      .as_ref()
      .and_then(|root_sequence| root_sequence.get("nuc"))
      .map(String::as_str)
  }
}

pub fn check_ref_seq_mismatch(
  standalone_ref_seq: impl AsRef<str>,
  tree_ref_seq: impl AsRef<str>,
) -> Result<(), Report> {
  if standalone_ref_seq.as_ref() != tree_ref_seq.as_ref() {
    warn!(
      r#"Nextclade detected that reference sequence provided does not exactly match reference (root) sequence in Auspice JSON.

     This could be due to one of the reasons:

     - Nextclade dataset author provided reference sequence and reference tree that are incompatible
     - The reference tree has been constructed incorrectly
     - The reference sequence provided using `--input-ref` CLI argument is not compatible with the reference tree in the dataset
     - The reference tree provided using `--input-tree` CLI argument is not compatible with the reference sequence in the dataset
     - The reference sequence provided using `&input-ref` parameter in Nextclade Web URL is not compatible with the reference tree in the dataset
     - The reference tree provided using `&input-tree` parameter in Nextclade Web URL is not compatible with the reference sequence in the dataset

     This warning signals that there is a potential for failures if the mismatch is not intended.
    "#
    );
  }

  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::io::json::json_parse;
  use pretty_assertions::assert_eq;

  // Absent `order` must be a strict no-op: it deserializes and re-serializes with no `order` key, so existing
  // datasets round-trip unchanged (back-compat).
  #[test]
  fn test_tree_ref_nodes_order_absent_is_no_op() -> Result<(), Report> {
    let desc: AuspiceRefNodesDesc = json_parse(r#"{ "default": "__root__" }"#)?;
    assert_eq!(None, desc.order);
    let value = serde_json::to_value(&desc)?;
    assert_eq!(None, value.get("order"));
    Ok(())
  }

  #[test]
  fn test_tree_ref_nodes_order_roundtrip() -> Result<(), Report> {
    let desc: AuspiceRefNodesDesc =
      json_parse(r#"{ "order": { "entries": ["Fermon", "__root__"], "others": "hide" } }"#)?;
    let expected = AuspiceRefNodesOrder {
      entries: vec_of_owned!["Fermon", "__root__"],
      others: RefNodesOrderOthers::Hide,
    };
    assert_eq!(Some(expected), desc.order);

    let value = serde_json::to_value(&desc)?;
    assert_eq!(
      &json!({ "entries": ["Fermon", "__root__"], "others": "hide" }),
      value.get("order").unwrap()
    );
    Ok(())
  }

  // `others` is optional and defaults to `Keep` (Rust `Default`), so an author may write only `entries`.
  #[test]
  fn test_tree_ref_nodes_order_others_defaults_keep() -> Result<(), Report> {
    let desc: AuspiceRefNodesDesc = json_parse(r#"{ "order": { "entries": ["Fermon"] } }"#)?;
    let order = desc.order.unwrap();
    assert_eq!(RefNodesOrderOthers::Keep, order.others);
    assert_eq!(vec_of_owned!["Fermon"], order.entries);
    Ok(())
  }
}
