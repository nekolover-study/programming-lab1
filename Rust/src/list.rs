type Link = Option<usize>;
struct Node<T> {
    value: T,
    next: Link,
    prev: Link,
}
#[derive(Default)]
pub struct List<T, const DOUBLE: bool> {
    slots: Vec<Option<Node<T>>>,
    free: Vec<usize>,
    head: Link,
    tail: Link,
}
impl<T, const D: bool> List<T, D> {
    pub fn size(&self) -> usize {
        self.slots.len() - self.free.len()
    }
    fn index(&self, i: usize) -> Link {
        if i >= self.size() {
            return None;
        }
        if D && i >= self.size() / 2 {
            let mut p = self.tail;
            for _ in i + 1..self.size() {
                p = self.slots[p?].as_ref()?.prev
            }
            return p;
        }
        let mut p = self.head;
        for _ in 0..i {
            p = self.slots[p?].as_ref()?.next
        }
        p
    }
    pub fn at(&mut self, i: usize) -> Option<&mut T> {
        let p = self.index(i)?;
        Some(&mut self.slots[p].as_mut()?.value)
    }
    pub fn insert(&mut self, i: usize, v: T) -> Option<()> {
        if i > self.size() {
            return None;
        }
        let left = if i == self.size() {
            self.tail
        } else {
            i.checked_sub(1).and_then(|j| self.index(j))
        };
        let right = if let Some(l) = left {
            self.slots[l].as_ref()?.next
        } else {
            self.head
        };
        let p = self.free.pop().unwrap_or_else(|| {
            self.slots.push(None);
            self.slots.len() - 1
        });
        self.slots[p] = Some(Node {
            value: v,
            next: right,
            prev: if D { left } else { None },
        });
        if let Some(l) = left {
            self.slots[l].as_mut()?.next = Some(p)
        } else {
            self.head = Some(p)
        }
        if let Some(r) = right {
            if D {
                self.slots[r].as_mut()?.prev = Some(p)
            }
        } else {
            self.tail = Some(p)
        }
        Some(())
    }
    pub fn push(&mut self, v: T) {
        self.insert(self.size(), v).unwrap()
    }
    pub fn erase(&mut self, i: usize) -> Option<T> {
        let p = self.index(i)?;
        let prev = if D {
            self.slots[p].as_ref()?.prev
        } else {
            i.checked_sub(1).and_then(|j| self.index(j))
        };
        let node = self.slots[p].take()?;
        if let Some(l) = prev {
            self.slots[l].as_mut()?.next = node.next
        } else {
            self.head = node.next
        }
        if let Some(r) = node.next {
            if D {
                self.slots[r].as_mut()?.prev = prev
            }
        } else {
            self.tail = prev
        }
        self.free.push(p);
        Some(node.value)
    }
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        let mut p = self.head;
        std::iter::from_fn(move || {
            let n = self.slots[p?].as_ref()?;
            p = n.next;
            Some(&n.value)
        })
    }
    pub fn find(&self, key: &T) -> Link
    where
        T: PartialEq,
    {
        self.iter().position(|v| v == key)
    }
    pub fn relative(&mut self, key: &T, after: bool, v: T) -> Option<()>
    where
        T: PartialEq,
    {
        self.insert(self.find(key)? + usize::from(after), v)
    }
    pub fn remove(&mut self, key: &T, delta: isize) -> Option<T>
    where
        T: PartialEq,
    {
        self.erase(self.find(key)?.checked_add_signed(delta)?)
    }
}
