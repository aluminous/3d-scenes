//! Things sorted into square cells, so that the ones near a place are found quickly.
use super::HALF;

pub(crate) struct Grid<T> {
    /// Side of a cell in metres.
    size: f64,
    /// Cells along a side of the map.
    n: usize,
    cells: Vec<Vec<T>>,
}

impl<T> Grid<T> {
    pub fn new(size: f64) -> Self {
        let n = (2.0 * HALF / size).ceil() as usize;
        Grid { size, n, cells: std::iter::repeat_with(Vec::new).take(n * n).collect() }
    }

    fn cell(&self, along: f64) -> usize {
        (((along + HALF) / self.size) as usize).min(self.n - 1)
    }

    pub fn insert(&mut self, x: f64, z: f64, thing: T) {
        let cell = self.cell(z) * self.n + self.cell(x);
        self.cells[cell].push(thing);
    }

    /// Everything in the cell of this place and in the eight around it: all that is less than a cell away, and more.
    pub fn around(&self, x: f64, z: f64) -> impl Iterator<Item = &T> {
        let (column, row) = (self.cell(x), self.cell(z));
        let columns = column.saturating_sub(1)..(column + 2).min(self.n);
        let rows = row.saturating_sub(1)..(row + 2).min(self.n);
        rows.flat_map(move |row| &self.cells[row * self.n + columns.start..row * self.n + columns.end]).flatten()
    }
}
