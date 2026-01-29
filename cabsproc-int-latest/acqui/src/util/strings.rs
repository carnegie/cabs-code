use std::collections::BTreeSet;
use std::rc::Rc;


#[derive(Default, Debug)]
pub struct Strings {
    set: BTreeSet<Rc<str>>
}


impl Strings {
    pub fn new() -> Strings {
        Strings { set: BTreeSet::new() }
    }


    pub fn insert_opt(&mut self, new: &str) -> Option<Rc<str>> {
        if new.is_empty() { return None }
        Some(self.insert(new))
    }


    pub fn insert<A>(&mut self, new: A) -> Rc<str>
    where A: AsRef<str> + Into<Rc<str>> {
        if let Some(found) = self.set.get(new.as_ref()) {
            return found.clone();
        }
        let new = new.into();
        let status = self.set.insert(new.clone());
        debug_assert!(status);
        new
    }
}


// might move trait up...
pub trait AsStr {
    fn as_str(&self) -> &str;
}

impl AsStr for Option<Rc<str>> {
    fn as_str(&self) -> &str {
        #[allow(clippy::manual_unwrap_or_default)]
        if let Some(ref s) = *self {
            s
        } else { "" }
    }
}


#[cfg(test)]
mod tests {
    use super::Strings;

    #[test]
    fn insert() {
        let mut strings = Strings::new();
        let a = strings.insert("Gneiss");
        let b = strings.insert("Gabbro");
        let c = strings.insert("Gneiss".to_string());
        let d = strings.insert(a.clone());

        println!("{:#?}", strings);
        println!("{} {} {}", a, b, c);

        assert_eq!(&*a, "Gneiss");
        assert_eq!(&*b, "Gabbro");
        assert_eq!(a, c);
        assert_eq!(a, d);
        assert!(strings.set.len() == 2);
    }
}
