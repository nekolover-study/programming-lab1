#[derive(Default)]
pub struct CompleteTree<T> {
    nodes: Vec<(T, [Option<usize>; 2])>,
}
impl<T: PartialEq> CompleteTree<T> {
    pub fn insert(&mut self, x: T) {
        let i = self.nodes.len();
        self.nodes.push((x, [None, None]));
        if i > 0 {
            self.nodes[(i - 1) / 2].1[(i - 1) % 2] = Some(i)
        }
    }
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.nodes.iter().map(|n| &n.0)
    }
    pub fn contains(&self, x: &T) -> bool {
        self.iter().any(|v| v == x)
    }
    pub fn complete(&self) -> bool {
        let mut next = 1;
        let mut gap = false;
        for (_, links) in &self.nodes {
            for child in links {
                match child {
                    None => gap = true,
                    Some(i) if !gap && *i == next => next += 1,
                    _ => return false,
                }
            }
        }
        self.nodes.is_empty() || next == self.nodes.len()
    }
}
