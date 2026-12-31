//! The printed tables, which stand in `tables/` word for word as in docs/design/articles.

/// A table with its first column as the names of its rows.
pub struct Table {
    pub rows: Vec<Row>,
}

pub struct Row {
    pub name: String,
    pub cells: Vec<String>,
}

impl Table {
    /// Without its head.
    pub fn read(text: &str) -> Table {
        let plain = |cell: &str| cell.trim().replace("**", "").replace('`', "");
        let row = |line: &str| {
            let mut cells = line.trim().trim_matches('|').split('|').map(plain);
            Row { name: cells.next().unwrap_or(String::new()), cells: cells.collect() }
        };
        Table { rows: text.lines().skip(2).map(row).collect() }
    }

    /// # Panics
    /// If the table has no such row.
    pub fn row(&self, name: &str) -> &Row {
        self.rows.iter().find(|row| row.name == name).unwrap_or_else(|| panic!("the table has no row {name}"))
    }

    /// # Panics
    /// If the names of the rows aren't these, in this order, because then a row of the document has no test.
    pub fn has_rows<'n>(&self, names: impl Iterator<Item = &'n str>) {
        let (ours, printed): (Vec<&str>, Vec<&str>) = (names.collect(), self.rows.iter().map(|row| row.name.as_str()).collect());
        if ours != printed {
            panic!("the test has the rows {ours:?}, and the table {printed:?}");
        }
    }
}

impl Row {
    /// Every number of the row, also where two stand in one cell.
    ///
    /// # Panics
    /// If a cell holds anything else.
    pub fn numbers(&self) -> Vec<f64> {
        let number = |text: &str| text.replace(',', "").replace('−', "-").replace("over 10⁸", "1e8").parse();
        let cells = self.cells.iter().flat_map(|cell| cell.split(", "));
        cells.map(|text| number(text).unwrap_or_else(|_| panic!("{text} in the row {} isn't a number", self.name))).collect()
    }
}
