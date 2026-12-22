#[derive(Default)]
pub struct Array<T> {
    data: Vec<T>,
}
impl<T> Array<T> {
    pub fn size(&self) -> usize {
        self.data.len()
    }
    pub fn push(&mut self, v: T) {
        self.data.push(v)
    }
    pub fn insert(&mut self, i: usize, v: T) -> Option<()> {
        if i > self.size() {
            return None;
        }
        self.data.push(v);
        self.data[i..].rotate_right(1);
        Some(())
    }
    pub fn erase(&mut self, i: usize) -> Option<T> {
        if i >= self.size() {
            return None;
        }
        self.data[i..].rotate_left(1);
        self.data.pop()
    }
    pub fn at(&mut self, i: usize) -> Option<&mut T> {
        self.data.get_mut(i)
    }
    pub fn slice(&self) -> &[T] {
        &self.data
    }
    pub fn sort(&mut self)
    where
        T: Ord,
    {
        self.data.sort_unstable()
    }
}
