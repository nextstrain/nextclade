use crate::tree::tree::{AuspiceGraph, AuspiceGraphNodePayload};
use eyre::Report;
use itertools::Itertools;
use serde_json::json;

/// Auspice tip label option that hides all tip labels
const TIP_LABEL_NONE: &str = "none";

/// Decide what Nextclade does with the default tip label of the reference tree (`meta.display_defaults.tip_label`).
///
/// Auspice shows `node_attrs.<tip_label>.value` as the label of each tip, without a fallback to the node name, so a
/// query node needs this attribute to have a label. Auspice rejects a default that no node has. Call this function
/// before the query nodes are attached, because the decision must see only the reference nodes.
pub fn tip_label_action(reference_graph: &AuspiceGraph) -> Result<TipLabelAction, Report> {
  let Some(key) = reference_graph.data.meta.display_defaults.tip_label.as_deref() else {
    return Ok(TipLabelAction::Unchanged);
  };
  if key == TIP_LABEL_NONE {
    return Ok(TipLabelAction::Unchanged);
  }

  let values: Vec<serde_json::Value> = reference_graph
    .iter_nodes()
    .map(|node| node.payload().node_attrs.attr_value(key))
    .flatten_ok()
    .try_collect()?;

  let key = key.to_owned();
  Ok(if values.is_empty() {
    TipLabelAction::Drop { key }
  } else if values.iter().all(serde_json::Value::is_string) {
    TipLabelAction::Fill { key }
  } else {
    TipLabelAction::Unchanged
  })
}

/// Write the name of a query node into its tip label attribute `key`, unless the node already has this attribute
pub fn query_node_fill_tip_label(node: &mut AuspiceGraphNodePayload, key: &str) -> Result<(), Report> {
  if node.node_attrs.attr_value(key)?.is_none() {
    node.node_attrs.other[key] = json!({ "value": node.name });
  }
  Ok(())
}

/// What Nextclade does with the default tip label of the reference tree
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TipLabelAction {
  /// Keep the default and add nothing to query nodes: no default, labels hidden, or values that are not names, such as
  /// dates
  Unchanged,

  /// Remove the default, because no reference node has the attribute
  Drop { key: String },

  /// Keep the default and write the name of each query node into the attribute
  Fill { key: String },
}

impl TipLabelAction {
  /// Return the attribute to fill on query nodes
  pub fn fill_key(&self) -> Option<&str> {
    match self {
      Self::Fill { key } => Some(key),
      Self::Unchanged | Self::Drop { .. } => None,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::o;
  use crate::tree::tree::{AuspiceTree, TreeNodeAttr};
  use pretty_assertions::assert_eq;
  use rstest::rstest;
  use serde_json::Value;

  #[rustfmt::skip]
  #[rstest]
  #[case::name_attribute(      json!({ "tip_label": "strain_display" }), [json!({ "strain_display": { "value": "USA/1/2020" } }), json!({})],                        TipLabelAction::Fill { key: o!("strain_display") })]
  #[case::typed_attribute(     json!({ "tip_label": "clade_membership" }), [json!({ "clade_membership": { "value": "B1" } }), json!({})],                          TipLabelAction::Fill { key: o!("clade_membership") })]
  #[case::no_default(          json!({}),                                [json!({ "strain": { "value": "USA/1/2020" } }), json!({})],                                TipLabelAction::Unchanged)]
  #[case::labels_hidden(       json!({ "tip_label": "none" }),           [json!({}), json!({})],                                                                  TipLabelAction::Unchanged)]
  #[case::dates(               json!({ "tip_label": "num_date" }),       [json!({ "num_date": { "value": 2020.5 } }), json!({ "num_date": { "value": 2021.1 } })], TipLabelAction::Unchanged)]
  #[case::attribute_on_no_node(json!({ "tip_label": "strain" }),         [json!({ "accession": { "value": "MK989714" } }), json!({})],                              TipLabelAction::Drop { key: o!("strain") })]
  #[trace]
  fn decides_tip_label_action_from_reference_nodes(
    #[case] display_defaults: Value,
    #[case] tip_attrs: [Value; 2],
    #[case] expected: TipLabelAction,
  ) -> Result<(), Report> {
    let graph = reference_tree(&display_defaults, tip_attrs);
    let actual = tip_label_action(&graph)?;
    assert_eq!(expected, actual);
    Ok(())
  }

  #[test]
  fn fills_query_node_name_into_tip_label_attribute() -> Result<(), Report> {
    let mut node = AuspiceGraphNodePayload::new("my_sequence");
    query_node_fill_tip_label(&mut node, "strain")?;
    assert_eq!(
      json!({ "strain": { "value": "my_sequence" } }),
      serde_json::to_value(&node.node_attrs)?
    );
    Ok(())
  }

  #[test]
  fn keeps_attribute_that_query_node_already_has() -> Result<(), Report> {
    let mut node = AuspiceGraphNodePayload::new("my_sequence");
    node.node_attrs.clade_membership = Some(TreeNodeAttr::new("B1"));
    query_node_fill_tip_label(&mut node, "clade_membership")?;
    assert_eq!(
      json!({ "clade_membership": { "value": "B1" } }),
      serde_json::to_value(&node.node_attrs)?
    );
    Ok(())
  }

  fn reference_tree(display_defaults: &Value, tip_attrs: [Value; 2]) -> AuspiceGraph {
    let [tip_a, tip_b] = tip_attrs;
    let json = json!({
      "version": "v2",
      "meta": { "display_defaults": display_defaults },
      "tree": {
        "name": "root",
        "node_attrs": { "div": 0 },
        "children": [
          { "name": "A", "node_attrs": tip_a },
          { "name": "B", "node_attrs": tip_b }
        ]
      }
    });
    AuspiceGraph::from_auspice_tree(AuspiceTree::from_str(json.to_string()).unwrap()).unwrap()
  }
}
