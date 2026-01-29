use std::fmt::Display;
use std::io::Write;
use std::any::Any;

pub type Result = ::std::io::Result<()>;


/// A custom-loggable struct.
pub trait Loggable {
    fn log(&self, logger: &mut dyn Logs) -> Result;
}

pub trait Loggable2 {
    fn log(&self, logger: &mut Logger) -> Result;
}


pub struct Logger<'a> {
    backend: &'a mut dyn Logs
}

impl<'a> Logger<'a> {
    pub fn new(backend: &'a mut dyn Logs) -> Logger<'a> {
        Logger { backend }
    }

    pub fn val<T: Display>(&mut self, tag: &str, val: T) -> Result {
        self.backend.log_item(tag, &val)
    }

    pub fn opt<T: Display>(&mut self, tag: &str, val: &Option<T>) -> Result {
        if let Some(ref val) = *val {
            self.backend.log_item(tag, &val)
        } else {
            Ok(())
        }
    }

    pub fn obj<T: Loggable2>(&mut self, _tag: &str, obj: &T) -> Result {
        // might request sub-logs here...

        // print heading (raising indentation)
        obj.log(self)
        // print closing (lowering indentation)
    }
}


/// The `Logs` trait allows for logging to a destination.
///
/// Implementors of the `Logs` trait are called Loggers.
pub trait Logs {
    fn log_isize(&mut self, key: &str, val: isize) -> Result;
    fn log_usize(&mut self, key: &str, val: usize) -> Result;
    fn log_item(&mut self, key: &str, val: &dyn Display) -> Result;

    fn log_opt(&mut self, _key: &str, _val: &dyn Any) -> Result {
        Ok(())
    }

    fn log_struct(&mut self, key: &str, val: &dyn Loggable) -> Result;
}

/// A logger for human-friendly output, following own non-conventions.
///
/// Might need to come up with a niftyer name for this one.
pub struct MyLogger<'a> {
    dest: &'a mut dyn Write,
    indent: usize,
}


impl<'a> MyLogger<'a> {
    pub fn new(dest: &'a mut dyn Write) -> Self {
        Self {
            dest,
            indent: 0,
        }
    }
}


impl Logs for MyLogger<'_> {
    fn log_isize(&mut self, label: &str, val: isize) -> Result {
        writeln!(self.dest, "{1:0$}{2}: {3}", self.indent, "", label, val)
    }

    fn log_usize(&mut self, label: &str, val: usize) -> Result {
        writeln!(self.dest, "{1:0$}{2}: {3}", self.indent, "", label, val)
    }

    fn log_item(&mut self, label: &str, object: &dyn Display) -> Result {
        writeln!(self.dest, "{1:0$}{2}: {3}", self.indent, "", label, object)
    }


/*
    fn log_opt(&mut self, label: &str, object: Option<&Display>) -> Result {
        if let Some(object) = object {
            writeln!(self.dest, "{1:0$}{2}: {3}", self.indent, "", label, object)
        } else { Ok(()) }
    }
*/
    fn log_struct(&mut self, label: &str, object: &dyn Loggable) -> Result {
        writeln!(self.dest, "{1:0$}{2}:", self.indent, "", label)?;
        let mut sub = MyLogger {
            dest: self.dest,
            indent: self.indent + 2,
        };
        object.log(&mut sub)
    }
}


/// An experimental logger to generate XML output.
///
/// Mainly just a proof-of-concept right now.
pub struct XmlLogger<'a> {
    dest: &'a mut dyn Write,
    indent: usize,
}


impl<'a> XmlLogger<'a> {
    pub fn new(dest: &'a mut dyn Write) -> Self {
        Self {
            dest,
            indent: 0,
        }
    }
}


impl Logs for XmlLogger<'_> {
    fn log_isize(&mut self, label: &str, val: isize) -> Result {
        writeln!(self.dest,
                 "{1:0$}<{2}>{3}</{2}>",
                 self.indent,
                 "",
                 label,
                 val)
    }

    fn log_usize(&mut self, label: &str, val: usize) -> Result {
        writeln!(self.dest,
                 "{1:0$}<{2}>{3}</{2}>",
                 self.indent,
                 "",
                 label,
                 val)
    }

    fn log_struct(&mut self, label: &str, object: &dyn Loggable) -> Result {
        writeln!(self.dest, "{1:0$}<{2}>", self.indent, "", label)?;
        {
            let mut sub = XmlLogger {
                dest: self.dest,
                indent: self.indent + 2,
            };
            object.log(&mut sub)?;
        }
        writeln!(self.dest, "{1:0$}</{2}>", self.indent, "", label)
    }

    fn log_item(&mut self, label: &str, object: &dyn Display) -> Result {
        writeln!(self.dest,
                 "{1:0$}<{2}>{3}</{2}>",
                 self.indent,
                 "",
                 label,
                 object)
    }

/*
    fn log_opt(&mut self, label: &str, object: &Option<&Display>) -> Result {
        if let Some(object) = object {
            writeln!(self.dest, "{1:0$}<{2}>{3}</{2}>",
                self.indent, "", label, object)
        } else { Ok(()) }
    }
    */
}
