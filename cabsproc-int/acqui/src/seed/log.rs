use crate::util::time::Time;


/// LOG Event
///
/// A chunk of preformatted text (hopefully ASCII, here just [u8]..) and an associated timestamp.
/// todo: may add some sort of header line??
pub struct Event {
    pub time: Time,
    pub text: Box<[u8]>,
}

impl Event {
    pub fn new(time: Time, text: &[u8]) -> Event {
        let v = text.to_vec();
        Event {
            time,
            text: v.into_boxed_slice(),
        }
    }
}
