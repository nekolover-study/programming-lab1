use crate::List;

#[derive(Default)]
pub struct Buffer<T, const LIFO: bool> {
    data: List<T, false>,
}
pub type Stack<T> = Buffer<T, true>;
pub type Queue<T> = Buffer<T, false>;
impl<T, const L: bool> Buffer<T, L> {
    pub fn push(&mut self, x: T) {
        if L {
            self.data.insert(0, x).unwrap()
        } else {
            self.data.push(x)
        }
    }
    pub fn pop(&mut self) -> Option<T> {
        self.data.erase(0)
    }
    pub fn front(&self) -> Option<&T> {
        self.data.iter().next()
    }
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.data.iter()
    }
}
