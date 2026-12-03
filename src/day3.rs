#[derive(Clone, Debug, PartialEq)]
enum MapItem {
    Tree,
    Ground,
}

#[derive(Debug)]
struct MapItemError(char);

impl TryFrom<char> for MapItem {
    type Error = MapItemError;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Tree),
            '.' => Ok(Self::Ground),
            unknown => Err(MapItemError(unknown))
        }
    }
}

type MapLine = Vec<MapItem>;

struct Map {
    rows: Vec<MapLine>,
}

#[derive(Debug)]
struct MapPosError(char, usize);

impl Map {
    fn grid_size(&self) -> usize {
        // Assume the input is a square itself
        self.rows.len()
    }

    fn from_grid_pos(&self, x: usize, y: usize) -> Result<MapItem, MapPosError> {
        Ok(self.rows.get(y)
            .ok_or(MapPosError('y', y))?
            .get(x)
            .ok_or(MapPosError('x', x))?
            .clone())
    }

    fn find_squares_from(&self, x: usize, y: usize) -> Result<usize, MapPosError> {
        let mut offset: usize = 1;
        let mut num_squares: usize = 0;
        while offset < self.grid_size() - x && offset < self.grid_size() - y {
            if self._search_for_unrotated_square(x, y, offset)? {
                num_squares += 1;
            }
            // The angular rotation can cause an expected error so we handle that up here to stop the whole func aborting
            if self._search_for_rotated_square(x, y, offset).unwrap_or(false) {
                num_squares += 1;
            }
            offset += 1;
        }
        Ok(num_squares)
    }

    fn _search_for_unrotated_square(
            &self,
            x: usize,
            y: usize,
            offset: usize) -> Result<bool, MapPosError> {
        // var namings assume we are looking down into the grid with the origin point in the top left
        let right = self.from_grid_pos(x + offset, y)?;
        let down = self.from_grid_pos(x, y + offset)?;
        let diag = self.from_grid_pos(x + offset, y + offset)?;
        if [right, down, diag].iter().all(|x| *x == MapItem::Tree) {
            println!("Found square at x={},y={} + {}", x, y, offset);
            return Ok(true);
        }
        Ok(false)
    }

    fn _search_for_rotated_square(
            &self,
            x: usize,
            y: usize,
            offset: usize) -> Result<bool, MapPosError> {
        // var namings assume we are looking from the top left point and tracking that around as
        // it rotates clockwise.
        // if offset < 2 {
        //     // Offset of 1 would just look
        //     return Ok(false);
        // }
        for angular_offset in 1..self.grid_size() {
            let Some(br_x_offset) = (x + offset).checked_sub(angular_offset) else {
                break;
            };
            let Some(bl_y_offset) = (y + offset).checked_sub(angular_offset) else {
                break;
            };
            println!("Calculating x={},y={} offset={}, ang_offst={}", x, y, offset, angular_offset);
            let top_right = self.from_grid_pos(x + offset, y + angular_offset)?;
            let bot_right = self.from_grid_pos(br_x_offset, y + offset)?;
            let bot_left = self.from_grid_pos(x, bl_y_offset)?;
            if [top_right, bot_right, bot_left].iter().all(|x| *x == MapItem::Tree) {
                println!("Found square at x={},y={} + offset={} + angular_offset={}", x, y, offset, angular_offset);
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn search_for_squares(&self) -> Result<usize, MapPosError> {
        let mut num_squares = 0;
        for x in 0..self.grid_size() {
            for y in 0..self.grid_size() {
                let item = self.from_grid_pos(x, y)?;
                // if item == MapItem::Ground {
                //     continue;
                // }
                num_squares += self.find_squares_from(x, y)?;
            }
        }
        Ok(num_squares)
    }
}


pub fn day3(input: &str) {
    let map_h_lines: Vec<&str> = input.split('\n')
        .filter(|m| !m.is_empty())
        .collect();
    let mut map = Map {
        rows: Vec::with_capacity(map_h_lines.len())
    };
    for h_line in map_h_lines {
        map.rows.push(h_line.chars()
            .filter(|mi| !mi.is_whitespace())
            .map(|mi| MapItem::try_from(mi))
            .filter_map(|mi| mi.inspect_err(|e| eprintln!("Invalid map item: {}", e.0)).ok())
            .collect())
    }

    let num_squares = map.search_for_squares()
        .inspect_err(|e| eprintln!("Failed to perform operation at map pos: {}={}", e.0, e.1))
        .unwrap_or(0);
    println!("Found {} squares on the map", num_squares);
}