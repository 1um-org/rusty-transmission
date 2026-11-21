//! `small::unordered_map` / `small::unordered_set` (RULEBOOK 5.2): insertion-ordered linear
//! containers (keys need only `PartialEq`).

/// Insertion-ordered map. Replacing a value keeps the key's position; erasing keeps the
/// order of the remaining elements.
#[derive(Clone, Debug)]
pub struct UnorderedMap<K, V> {
    items: Vec<(K, V)>,
}

impl<K, V> Default for UnorderedMap<K, V> {
    fn default() -> Self {
        UnorderedMap { items: Vec::new() }
    }
}

impl<K: PartialEq, V> UnorderedMap<K, V> {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn len(&self) -> usize {
        self.items.len()
    }
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    pub fn clear(&mut self) {
        self.items.clear();
    }
    pub fn reserve(&mut self, n: usize) {
        self.items.reserve(n);
    }
    fn position(&self, k: &K) -> Option<usize> {
        self.items.iter().position(|(key, _)| key == k)
    }
    pub fn get(&self, k: &K) -> Option<&V> {
        self.position(k).map(|i| &self.items[i].1)
    }
    pub fn get_mut(&mut self, k: &K) -> Option<&mut V> {
        self.position(k).map(move |i| &mut self.items[i].1)
    }
    pub fn get_key_value(&self, k: &K) -> Option<(&K, &V)> {
        self.position(k)
            .map(|i| (&self.items[i].0, &self.items[i].1))
    }
    pub fn contains_key(&self, k: &K) -> bool {
        self.position(k).is_some()
    }
    /// Index of `k`, pushing `(k, make())` when absent; the flag is true when pushed.
    fn find_or_push(&mut self, k: K, make: impl FnOnce() -> V) -> (usize, bool) {
        match self.position(&k) {
            Some(i) => (i, false),
            None => {
                self.items.push((k, make()));
                (self.items.len() - 1, true)
            }
        }
    }
    /// `m.insert_or_assign(k, v)` / `m.insert(k, v)` returning the old value.
    pub fn insert(&mut self, k: K, v: V) -> Option<V> {
        let mut v = Some(v);
        let (i, pushed) = self.find_or_push(k, || v.take().expect("value is taken once"));
        match v {
            Some(v) if !pushed => Some(std::mem::replace(&mut self.items[i].1, v)),
            _ => None,
        }
    }
    /// `m.try_emplace(k, v)`: true when inserted.
    pub fn try_emplace(&mut self, k: K, v: V) -> bool {
        self.find_or_push(k, || v).1
    }
    /// `m[k]`: inserts a default value when absent.
    pub fn entry_or_default(&mut self, k: K) -> &mut V
    where
        V: Default,
    {
        let (i, _) = self.find_or_push(k, V::default);
        &mut self.items[i].1
    }
    pub fn remove(&mut self, k: &K) -> Option<V> {
        self.position(k).map(|i| self.items.remove(i).1)
    }
    pub fn retain(&mut self, mut f: impl FnMut(&K, &mut V) -> bool) {
        self.items.retain_mut(|(k, v)| f(k, v));
    }
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.items.iter().map(|(k, v)| (k, v))
    }
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&K, &mut V)> {
        self.items.iter_mut().map(|(k, v)| (&*k, v))
    }
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.items.iter().map(|(k, _)| k)
    }
    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.items.iter().map(|(_, v)| v)
    }
}

impl<K: PartialEq, V> FromIterator<(K, V)> for UnorderedMap<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(it: I) -> Self {
        let mut m = Self::new();
        for (k, v) in it {
            m.insert(k, v);
        }
        m
    }
}

impl<K, V> IntoIterator for UnorderedMap<K, V> {
    type Item = (K, V);
    type IntoIter = std::vec::IntoIter<(K, V)>;
    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}

/// Insertion-ordered set.
#[derive(Clone, Debug)]
pub struct UnorderedSet<T> {
    items: Vec<T>,
}

impl<T> Default for UnorderedSet<T> {
    fn default() -> Self {
        UnorderedSet { items: Vec::new() }
    }
}

impl<T: PartialEq> UnorderedSet<T> {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn len(&self) -> usize {
        self.items.len()
    }
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    pub fn clear(&mut self) {
        self.items.clear();
    }
    pub fn reserve(&mut self, n: usize) {
        self.items.reserve(n);
    }
    pub fn contains(&self, v: &T) -> bool {
        self.items.contains(v)
    }
    /// `set.insert(v).second`.
    pub fn insert(&mut self, v: T) -> bool {
        if self.contains(&v) {
            false
        } else {
            self.items.push(v);
            true
        }
    }
    pub fn remove(&mut self, v: &T) -> bool {
        match self.items.iter().position(|x| x == v) {
            Some(i) => {
                self.items.remove(i);
                true
            }
            None => false,
        }
    }
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.items.iter()
    }
    pub fn as_slice(&self) -> &[T] {
        &self.items
    }
}

impl<T: PartialEq> FromIterator<T> for UnorderedSet<T> {
    fn from_iter<I: IntoIterator<Item = T>>(it: I) -> Self {
        let mut s = Self::new();
        for v in it {
            s.insert(v);
        }
        s
    }
}

impl<T> IntoIterator for UnorderedSet<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_keeps_insertion_order() {
        let mut m = UnorderedMap::new();
        assert_eq!(m.insert(3, "c"), None);
        m.insert(1, "a");
        m.insert(2, "b");
        assert_eq!(m.insert(1, "A"), Some("a"));
        assert_eq!(m.keys().copied().collect::<Vec<_>>(), [3, 1, 2]);
        assert_eq!(m.get(&1), Some(&"A"));
        assert_eq!(m.remove(&3), Some("c"));
        assert_eq!(m.keys().copied().collect::<Vec<_>>(), [1, 2]);
        assert!(!m.try_emplace(1, "x"));
        assert!(m.try_emplace(9, "z"));
        *m.get_mut(&9).unwrap() = "Z";
        assert_eq!(m.values().copied().collect::<Vec<_>>(), ["A", "b", "Z"]);
        assert_eq!(m.len(), 3);
        m.retain(|k, _| *k != 2);
        assert!(!m.contains_key(&2));
        let mut c: UnorderedMap<&str, i32> = UnorderedMap::new();
        *c.entry_or_default("n") += 5;
        *c.entry_or_default("n") += 5;
        assert_eq!(c.get(&"n"), Some(&10));
        m.clear();
        assert!(m.is_empty());
    }

    #[test]
    fn set_keeps_insertion_order() {
        let mut s = UnorderedSet::new();
        assert!(s.insert(5));
        assert!(s.insert(1));
        assert!(!s.insert(5));
        assert!(s.insert(3));
        assert_eq!(s.as_slice(), &[5, 1, 3]);
        assert!(s.remove(&1));
        assert!(!s.remove(&1));
        assert_eq!(s.into_iter().collect::<Vec<_>>(), [5, 3]);
        let f: UnorderedSet<i32> = [2, 2, 1].into_iter().collect();
        assert_eq!(f.len(), 2);
    }
}

#[cfg(test)]
#[path = "small_libtests.rs"]
mod libtests;
