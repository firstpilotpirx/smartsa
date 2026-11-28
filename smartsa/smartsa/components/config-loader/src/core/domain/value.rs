use super::config_error::ConfigError;
use super::key_path::KeyPath;
use super::origin::Origin;

/// One node of the settings tree, as any layer reads it.
///
/// A number keeps its text, so no layer turns `0.10` into `0.1`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(String),
    Str(String),
    List(Vec<Self>),
    /// Keys in the order the layer gave them.
    Map(Vec<(String, Self)>),
}

impl Value {
    /// The leaves of this tree with their key paths, in tree order.
    ///
    /// Maps are flattened; the top-level `rules` list is keyed by each rule's
    /// `id`; any other list of maps is indexed; a list of scalars is one leaf.
    ///
    /// # Errors
    ///
    /// `DuplicateRuleId` when two rules share an id, with `origin` as its layer.
    pub fn flatten(&self, origin: &Origin) -> Result<Vec<(KeyPath, Self)>, ConfigError> {
        self.flatten_at(&KeyPath::root(), origin)
    }

    /// The leaves of this tree placed under `prefix`.
    ///
    /// # Errors
    ///
    /// As [`Value::flatten`].
    pub fn flatten_at(
        &self,
        prefix: &KeyPath,
        origin: &Origin,
    ) -> Result<Vec<(KeyPath, Self)>, ConfigError> {
        let mut leaves = Vec::new();
        self.flatten_into(prefix, origin, &mut leaves)?;
        Ok(leaves)
    }

    fn flatten_into(
        &self,
        prefix: &KeyPath,
        origin: &Origin,
        leaves: &mut Vec<(KeyPath, Self)>,
    ) -> Result<(), ConfigError> {
        match self {
            Self::Map(pairs) if !pairs.is_empty() => {
                for (key, value) in pairs {
                    let path = prefix.key(key);
                    match value {
                        Self::List(items) if *prefix == KeyPath::root() && key == RULES => {
                            flatten_rules(items, &path, origin, leaves)?;
                        }
                        _ => value.flatten_into(&path, origin, leaves)?,
                    }
                }
            }
            Self::List(items) if !items.is_empty() && items.iter().all(Self::is_map) => {
                for (position, item) in items.iter().enumerate() {
                    item.flatten_into(&prefix.index(position), origin, leaves)?;
                }
            }
            _ => leaves.push((prefix.clone(), self.clone())),
        }
        Ok(())
    }

    fn is_map(&self) -> bool {
        matches!(self, Self::Map(_))
    }

    /// The tree the leaves describe: the inverse of [`Value::flatten`], each
    /// rule rebuilt as a list item with its `id` first.
    #[must_use]
    pub fn unflatten(leaves: &[(KeyPath, Self)]) -> Self {
        let mut root = Node::Branch(Vec::new());
        for (path, value) in leaves {
            root.insert(path.segments(), value.clone());
        }
        root.into_value(true)
    }
}

const RULES: &str = "rules";
const ID: &str = "id";

fn flatten_rules(
    items: &[Value],
    path: &KeyPath,
    origin: &Origin,
    leaves: &mut Vec<(KeyPath, Value)>,
) -> Result<(), ConfigError> {
    let mut seen: Vec<&str> = Vec::new();
    for (position, item) in items.iter().enumerate() {
        let id = match item {
            Value::Map(pairs) => pairs.iter().find_map(|(key, value)| match value {
                Value::Str(id) if key == ID => Some(id.as_str()),
                _ => None,
            }),
            _ => None,
        };
        let Some(id) = id else {
            item.flatten_into(&path.index(position), origin, leaves)?;
            continue;
        };
        if seen.contains(&id) {
            return Err(ConfigError::DuplicateRuleId {
                id: id.to_owned(),
                origin: origin.clone(),
            });
        }
        seen.push(id);
        if let Value::Map(pairs) = item {
            let rest: Vec<(String, Value)> =
                pairs.iter().filter(|(key, _)| key != ID).cloned().collect();
            Value::Map(rest).flatten_into(&path.key(id), origin, leaves)?;
        }
    }
    Ok(())
}

/// A tree under construction: a branch keeps its children in insertion order.
enum Node {
    Leaf(Value),
    Branch(Vec<(String, Self)>),
}

impl Node {
    fn insert(&mut self, segments: &[String], value: Value) {
        let Some((first, rest)) = segments.split_first() else {
            *self = Self::Leaf(value);
            return;
        };
        if let Self::Leaf(_) = self {
            *self = Self::Branch(Vec::new());
        }
        if let Self::Branch(children) = self {
            let position = children
                .iter()
                .position(|(key, _)| key == first)
                .unwrap_or_else(|| {
                    children.push((first.clone(), Self::Branch(Vec::new())));
                    children.len() - 1
                });
            if let Some((_, child)) = children.get_mut(position) {
                child.insert(rest, value);
            }
        }
    }

    fn into_value(self, at_root: bool) -> Value {
        match self {
            Self::Leaf(value) => value,
            Self::Branch(children) => {
                if children.iter().all(|(key, _)| key.starts_with('[')) && !children.is_empty() {
                    return Value::List(
                        children
                            .into_iter()
                            .map(|(_, child)| child.into_value(false))
                            .collect(),
                    );
                }
                Value::Map(
                    children
                        .into_iter()
                        .map(|(key, child)| {
                            let value = if at_root && key == RULES {
                                child.into_rules()
                            } else {
                                child.into_value(false)
                            };
                            (key, value)
                        })
                        .collect(),
                )
            }
        }
    }

    fn into_rules(self) -> Value {
        let Self::Branch(children) = self else {
            return self.into_value(false);
        };
        Value::List(
            children
                .into_iter()
                .map(|(id, child)| {
                    if id.starts_with('[') {
                        return child.into_value(false);
                    }
                    let mut pairs = vec![(ID.to_owned(), Value::Str(id))];
                    if let Value::Map(rest) = child.into_value(false) {
                        pairs.extend(rest);
                    }
                    Value::Map(pairs)
                })
                .collect(),
        )
    }
}

#[cfg(test)]
#[path = "value_test.rs"]
mod value_test;
