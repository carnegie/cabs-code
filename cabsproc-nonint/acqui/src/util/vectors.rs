use std::collections::BTreeSet;
use std::rc::Rc;


#[derive(Default, Debug)]
pub struct Vectors<T: Clone + Ord + ::std::fmt::Debug> {
    set: BTreeSet<Rc<[T]>>
}


impl<T: Clone + Ord + ::std::fmt::Debug> Vectors<T> {
    pub fn new() -> Vectors<T> {
        Vectors { set: BTreeSet::new() }
    }

    pub fn insert_opt(&mut self, new: &[T]) -> Option<Rc<[T]>> {
        if new.is_empty() { return None }
        Some(self.insert(new))
    }

    pub fn insert_old(&mut self, new: &[T]) -> Rc<[T]> {
        if let Some(found) = self.set.get(new) {
            return found.clone();
        }
        let new = Rc::<[T]>::from(new);
        self.set.insert(new.clone());
        new
    }

    pub fn insert<A>(&mut self, new: A) -> Rc<[T]>
    where A: AsRef<[T]> + Into<Rc<[T]>> {
        if let Some(found) = self.set.get(new.as_ref()) {
            return found.clone();
        }
        let new = new.into();
        let status = self.set.insert(new.clone());
        debug_assert!(status);
        new
    }
}


// might be helpful... probably not
pub trait AsSlice<T> {
    fn as_slice(&self) -> &[T];
}

impl<T> AsSlice<T> for Option<Rc<[T]>> {
    #[allow(clippy::manual_unwrap_or_default)]
    fn as_slice(&self) -> &[T] {
        if let Some(ref s) = *self {
            s
        } else { &[] }
    }
}


#[test]
fn insert() {
    let mut vectors = Vectors::<u8>::new();
    let a = vectors.insert(&[1, 2, 3][..]);
    let b = vectors.insert(&[1, 2, 3, 4][..]);
    let c = vectors.insert(vec![1, 2, 3]);
    let d = vectors.insert(a.clone());
    println!("{:#?}", vectors);
    println!("{:?} {:?} {:?}", a, b, c);
    assert_eq!(c, d);
    assert!(vectors.set.len() == 2);
}
