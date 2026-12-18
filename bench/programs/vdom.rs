//! What a UI framework does on each update: build a new tree, compare it with the old, and list the patches.
mod harness;

enum Node { Text(String), Element(Element) }
struct Element { tag: &'static str, key: u64, attributes: Vec<(&'static str, String)>, children: Vec<Node> }

enum Patch { SetText(String), SetAttribute(u64, &'static str, String), Insert(u64), Remove(u64), Replace }

fn text(value: String) -> Node { Node::Text(value) }

fn view(rows: u64, step: u64) -> Node {
    let mut children = Vec::new();
    for key in 0..rows {
        if (key + step) % 50 == 0 { continue; }
        let chosen = key % 10 == step % 10;
        children.push(Node::Element(Element {
            tag: "li",
            key,
            attributes: vec![("class", if chosen { String::from("row chosen") } else { String::from("row") })],
            children: vec![
                Node::Element(Element { tag: "b", key: 0, attributes: Vec::new(), children: vec![text(format!("Item {key}"))] }),
                Node::Element(Element { tag: "i", key: 1, attributes: Vec::new(), children: vec![text((key * if chosen { step } else { 1 }).to_string())] }),
            ],
        }));
    }
    Node::Element(Element { tag: "ul", key: 0, attributes: Vec::new(), children })
}

fn key(node: &Node) -> u64 { match node { Node::Text(_) => u64::MAX, Node::Element(it) => it.key } }

fn diff(old: &Node, new: &Node, patches: &mut Vec<Patch>) {
    match (old, new) {
        (Node::Text(a), Node::Text(b)) => if a != b { patches.push(Patch::SetText(b.clone())); },
        (Node::Element(a), Node::Element(b)) => {
            if a.tag != b.tag || a.attributes.len() != b.attributes.len() { patches.push(Patch::Replace); return; }
            for i in 0..a.attributes.len() {
                if a.attributes[i].1 != b.attributes[i].1 {
                    patches.push(Patch::SetAttribute(b.key, b.attributes[i].0, b.attributes[i].1.clone()));
                }
            }
            // Both lists are in the order of their keys.
            let (mut i, mut j) = (0, 0);
            while i < a.children.len() || j < b.children.len() {
                if j == b.children.len() || (i < a.children.len() && key(&a.children[i]) < key(&b.children[j])) {
                    patches.push(Patch::Remove(key(&a.children[i])));
                    i += 1;
                } else if i == a.children.len() || key(&b.children[j]) < key(&a.children[i]) {
                    patches.push(Patch::Insert(key(&b.children[j])));
                    j += 1;
                } else {
                    diff(&a.children[i], &b.children[j], patches);
                    i += 1;
                    j += 1;
                }
            }
        }
        _ => patches.push(Patch::Replace),
    }
}

fn main() {
    harness::run("vdom", || {
        let mut old = view(2000, 0);
        let mut sum = 0;
        for step in 1..=20 {
            let new = view(2000, step);
            let mut patches = Vec::new();
            diff(&old, &new, &mut patches);
            for patch in patches.iter() {
                sum = harness::mix(sum, match patch {
                    Patch::SetText(text) => text.len() as u64,
                    Patch::SetAttribute(key, name, value) => key + name.len() as u64 + value.len() as u64,
                    Patch::Insert(key) => key * 3,
                    Patch::Remove(key) => key * 5,
                    Patch::Replace => 1,
                });
            }
            sum = harness::mix(sum, patches.len() as u64);
            old = new;
        }
        sum
    });
}
