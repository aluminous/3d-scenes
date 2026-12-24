//! Scanned models of ferns, stones and wood, simplified and stored as whole numbers in one JSON file:
//! `{"name": {"v": [x, y, z, normal x, y, z, u, v, ...], "i": [...]}, ...}` with lengths in millimetres, normals of
//! length 127, and 4096 for the full width of a picture.
use std::collections::HashMap;

/// One scanned model.
#[derive(Clone, Debug, Default)]
pub(crate) struct Scan {
    pub corners: Vec<[i32; 8]>,
    pub i: Vec<u32>,
}

/// All of them.
pub struct Scans {
    pub(crate) ferns: [Scan; 2],
    pub(crate) rocks: [Scan; 3],
    pub(crate) log: Scan,
    pub(crate) stump: Scan,
    pub(crate) boulder: Scan,
    /// The same boulder with a tenth of the triangles.
    pub(crate) far_boulder: Scan,
}

impl Scans {
    /// Reads `models.json`.
    pub fn parse(json: &str) -> Result<Scans, String> {
        let mut models = HashMap::new();
        let mut reader = Reader { json: json.as_bytes(), at: 0 };
        reader.each_entry(|reader, name| {
            models.insert(name, reader.scan()?);
            Ok(())
        })?;
        let mut take = |name: &str| models.remove(name).ok_or_else(|| format!("no model called {name}"));
        Ok(Scans {
            ferns: [take("fern0")?, take("fern1")?],
            rocks: [take("rock0")?, take("rock1")?, take("rock2")?],
            log: take("log")?,
            stump: take("stump")?,
            boulder: take("boulder")?,
            far_boulder: take("boulderlo")?,
        })
    }
}

/// Reads as much of JSON as this file needs: objects, plain strings and lists of whole numbers.
struct Reader<'a> {
    json: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    /// The next byte that is not space, without taking it.
    fn peek(&mut self) -> Option<u8> {
        while self.json.get(self.at).is_some_and(u8::is_ascii_whitespace) {
            self.at += 1;
        }
        self.json.get(self.at).copied()
    }

    fn take(&mut self, wanted: u8) -> bool {
        let found = self.peek() == Some(wanted);
        self.at += usize::from(found);
        found
    }

    fn expect(&mut self, wanted: u8) -> Result<(), String> {
        if self.take(wanted) { Ok(()) } else { Err(format!("byte {}: expected {}", self.at, wanted as char)) }
    }

    /// Takes bytes for as long as they fit.
    fn run(&mut self, fits: impl Fn(u8) -> bool) -> &'a str {
        let start = self.at;
        while self.json.get(self.at).is_some_and(|&byte| fits(byte)) {
            self.at += 1;
        }
        std::str::from_utf8(&self.json[start..self.at]).unwrap_or_default()
    }

    /// Goes through an object. `read` gets each name and has to read its value.
    fn each_entry(&mut self, mut read: impl FnMut(&mut Self, &'a str) -> Result<(), String>) -> Result<(), String> {
        self.expect(b'{')?;
        while !self.take(b'}') {
            self.expect(b'"')?;
            let name = self.run(|byte| byte != b'"');
            self.expect(b'"')?;
            self.expect(b':')?;
            read(self, name)?;
            self.take(b',');
        }
        Ok(())
    }

    fn numbers(&mut self) -> Result<Vec<i32>, String> {
        let mut numbers = Vec::new();
        self.expect(b'[')?;
        while !self.take(b']') {
            let number = self.run(|byte| byte == b'-' || byte.is_ascii_digit());
            numbers.push(number.parse().map_err(|_| format!("byte {}: expected a whole number", self.at))?);
            self.take(b',');
        }
        Ok(numbers)
    }

    fn scan(&mut self) -> Result<Scan, String> {
        let mut scan = Scan::default();
        self.each_entry(|reader, name| {
            let numbers = reader.numbers()?;
            match name {
                "v" => scan.corners = numbers.as_chunks().0.to_vec(),
                "i" => scan.i = numbers.into_iter().map(|i| i as u32).collect(),
                _ => {}
            }
            Ok(())
        })?;
        match scan.i.iter().max() {
            Some(&last) if last as usize >= scan.corners.len() => Err(format!("corner {last} does not exist")),
            _ => Ok(scan),
        }
    }
}
