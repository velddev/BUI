//! The element tree a render builds, as data: what a window would lay out and
//! paint, read without layout, paint or the window loop.

use crate::element::{AnyElement, Listeners};

/// One element (or text run) of a [`Built`] tree.
#[derive(Clone)]
pub struct BuiltNode {
    /// The tag (`div`, `span`, `button` ...), `#text` for a text run.
    pub tag: &'static str,
    /// `.id(..)`.
    pub id: Option<String>,
    /// `.class(..)`, split on whitespace.
    pub classes: Vec<String>,
    /// Every attribute, `id` and `class` included.
    pub attrs: Vec<(String, String)>,
    /// A text run's text.
    pub text: Option<String>,
    /// The parent's index, none for the root.
    pub parent: Option<usize>,
    /// The children's indices, in order.
    pub children: Vec<usize>,
    pub(crate) listeners: Option<std::rc::Rc<Listeners>>,
}

impl BuiltNode {
    /// Whether it has `class`.
    pub fn has_class(&self, class: &str) -> bool {
        self.classes.iter().any(|c| c == class)
    }

    /// Its attribute `name`.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }

    /// Whether it is turned off (`.disabled(true)`).
    pub fn disabled(&self) -> bool {
        self.attr("disabled").is_some()
    }

    /// Whether a click on it is heard by its own listeners.
    pub fn clickable(&self) -> bool {
        self.listeners.as_ref().is_some_and(|l| !l.click.is_empty())
    }
}

/// A view's element tree as data, in tree order (the root first): what
/// [`crate::App::build_only`] returns.
#[derive(Clone, Default)]
pub struct Built {
    /// Every element and text run.
    pub nodes: Vec<BuiltNode>,
}

impl Built {
    pub(crate) fn of(root: AnyElement) -> Built {
        let mut built = Built::default();
        built.add(root, None);
        built
    }

    fn add(&mut self, el: AnyElement, parent: Option<usize>) {
        let at = self.nodes.len();
        if let Some(p) = parent {
            self.nodes[p].children.push(at);
        }
        match el {
            AnyElement::Text(t) => self.nodes.push(BuiltNode {
                tag: "#text",
                id: None,
                classes: Vec::new(),
                attrs: Vec::new(),
                text: Some(t.to_string()),
                parent,
                children: Vec::new(),
                listeners: None,
            }),
            AnyElement::Element(mut d) => {
                let attrs: Vec<(String, String)> = d.attrs.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect();
                let id = attrs.iter().rev().find(|(n, _)| n == "id").map(|(_, v)| v.clone());
                let classes = attrs.iter().find(|(n, _)| n == "class").map(|(_, v)| v.split_whitespace().map(str::to_owned).collect()).unwrap_or_default();
                let children = std::mem::take(&mut d.children);
                self.nodes.push(BuiltNode { tag: d.tag, id, classes, attrs, text: None, parent, children: Vec::new(), listeners: d.listeners.take().map(std::rc::Rc::from) });
                for c in children {
                    self.add(c, Some(at));
                }
            }
        }
    }

    /// The element with `.id(id)`.
    pub fn find(&self, id: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n.id.as_deref() == Some(id))
    }

    /// Whether an element has `.id(id)`.
    pub fn has(&self, id: &str) -> bool {
        self.find(id).is_some()
    }

    /// The element with `.id(id)`.
    pub fn node(&self, id: &str) -> Option<&BuiltNode> {
        self.find(id).map(|i| &self.nodes[i])
    }

    /// Every element with `class`, in tree order.
    pub fn with_class<'a>(&'a self, class: &'a str) -> impl Iterator<Item = &'a BuiltNode> + 'a {
        self.nodes.iter().filter(move |n| n.has_class(class))
    }

    /// The text runs under node `at`, its own included, joined by spaces.
    pub fn text_under(&self, at: usize) -> String {
        let mut out = Vec::new();
        self.collect_text(at, &mut out);
        out.join(" ")
    }

    fn collect_text(&self, at: usize, out: &mut Vec<String>) {
        let n = &self.nodes[at];
        if let Some(t) = n.text.as_ref().filter(|t| !t.trim().is_empty()) {
            out.push(t.trim().to_owned());
        }
        for &c in &n.children {
            self.collect_text(c, out);
        }
    }

    /// The text under the element with `.id(id)`.
    pub fn text_of(&self, id: &str) -> Option<String> {
        self.find(id).map(|i| self.text_under(i))
    }

    /// Whether node `at` is under node `ancestor`.
    pub fn is_under(&self, at: usize, ancestor: usize) -> bool {
        let mut cur = self.nodes[at].parent;
        while let Some(p) = cur {
            if p == ancestor {
                return true;
            }
            cur = self.nodes[p].parent;
        }
        false
    }
}
