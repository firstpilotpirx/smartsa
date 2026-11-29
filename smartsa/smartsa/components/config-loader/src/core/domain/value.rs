use super::key_path::KeyPath;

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
    /// Maps are flattened; a list of maps is indexed; a list of scalars is
    /// one leaf.
    #[must_use]
    pub fn flatten(&self) -> Vec<(KeyPath, Self)> {
        self.flatten_at(&KeyPath::root())
    }

    /// The leaves of this tree placed under `prefix`.
    #[must_use]
    pub fn flatten_at(&self, prefix: &KeyPath) -> Vec<(KeyPath, Self)> {
        let mut leaves = Vec::new();
        self.flatten_into(prefix, &mut leaves);
        leaves
    }

    fn flatten_into(&self, prefix: &KeyPath, leaves: &mut Vec<(KeyPath, Self)>) {
        match self {
            Self::Map(pairs) if !pairs.is_empty() => {
                for (key, value) in pairs {
                    value.flatten_into(&prefix.key(key), leaves);
                }
            }
            Self::List(items) if !items.is_empty() && items.iter().all(Self::is_map) => {
                for (position, item) in items.iter().enumerate() {
                    item.flatten_into(&prefix.index(position), leaves);
                }
            }
            _ => leaves.push((prefix.clone(), self.clone())),
        }
    }

    fn is_map(&self) -> bool {
        matches!(self, Self::Map(_))
    }

    /// The tree the leaves describe: the inverse of [`Value::flatten`].
    #[must_use]
    pub fn unflatten(leaves: &[(KeyPath, Self)]) -> Self {
        let mut root = Node::Branch(Vec::new());
        for (path, value) in leaves {
            root.insert(path.segments(), value.clone());
        }
        root.into_value()
    }

    /// The child at `name` of a map; `None` for any other value.
    #[must_use]
    pub fn child(&self, name: &str) -> Option<&Self> {
        match self {
            Self::Map(pairs) => pairs.iter().find(|(key, _)| key == name).map(|(_, v)| v),
            _ => None,
        }
    }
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

    fn into_value(self) -> Value {
        match self {
            Self::Leaf(value) => value,
            Self::Branch(children) => {
                if children.iter().all(|(key, _)| key.starts_with('[')) && !children.is_empty() {
                    return Value::List(
                        children
                            .into_iter()
                            .map(|(_, child)| child.into_value())
                            .collect(),
                    );
                }
                Value::Map(
                    children
                        .into_iter()
                        .map(|(key, child)| (key, child.into_value()))
                        .collect(),
                )
            }
        }
    }
}

#[cfg(test)]
#[path = "value_test.rs"]
mod value_test;
