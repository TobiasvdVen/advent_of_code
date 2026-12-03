#[derive(Eq, PartialEq, Debug, Copy, Clone)]
pub enum Waypoint {
    R = 0,
    O = 1,
    Y = 2,
    G = 3,
    B = 4,
    V = 5,
}

impl Default for Waypoint {
    fn default() -> Self {
        Waypoint::R
    }
}

impl Waypoint {
    pub fn to_char(&self) -> char {
        match self {
            Waypoint::R => 'r',
            Waypoint::O => 'o',
            Waypoint::Y => 'y',
            Waypoint::G => 'g',
            Waypoint::B => 'b',
            Waypoint::V => 'v',
        }
    }
}

impl Ord for Waypoint {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let a = *self as i64;
        let b = *other as i64;

        a.cmp(&b)
    }
}

impl PartialOrd for Waypoint {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl TryFrom<char> for Waypoint {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Waypoint::R),
            'o' => Ok(Waypoint::O),
            'y' => Ok(Waypoint::Y),
            'g' => Ok(Waypoint::G),
            'b' => Ok(Waypoint::B),
            'v' => Ok(Waypoint::V),
            _ => Err(value),
        }
    }
}

#[derive(Default)]
struct Train {
    waypoint: Waypoint,
}

impl Train {
    pub fn go_to(&mut self, waypoint: &Waypoint) -> i64 {
        let from = self.waypoint as i64;
        let to = *waypoint as i64;

        if to == from {
            return 6;
        }

        let distance = (to - from + 6) % 6;
        //eprintln!("Go from {current:?} to {waypoint:?}, traveled: {distance}");
        self.waypoint = *waypoint;

        distance
    }

    fn travel(&mut self, stops: &[Waypoint]) -> i64 {
        stops.iter().map(|waypoint| self.go_to(waypoint)).sum()
    }
}

fn try_waypoints(input: &str) -> Result<Vec<Waypoint>, char> {
    input.chars().map(Waypoint::try_from).collect()
}

pub fn day_2() -> i64 {
    let input = try_waypoints(INPUT).unwrap();
    let mut train = Train::default();

    train.travel(&input)
}

pub fn day_2_rearranged(waypoints: &[Waypoint]) -> Vec<Waypoint> {
    let mut vec: Vec<Waypoint> = waypoints.into_iter().map(|w| *w).collect();

    vec.sort();

    let mut rs = Vec::from_iter(vec.iter().take_while(|w| **w == Waypoint::R).map(|w| *w));

    let mut rest: Vec<Waypoint> = vec.into_iter().skip(rs.len()).collect();
    rest.reverse();
    rs.append(&mut rest);

    rs
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use crate::year_2026::day_2::{INPUT, Train, day_2, day_2_rearranged, try_waypoints};

    #[test]
    pub fn test_day_2() {
        let result = day_2();

        println!("Distance: {result}");
    }

    #[test]
    pub fn test_day_2_rearrange() {
        let input = try_waypoints(INPUT).unwrap();
        let rearranged = day_2_rearranged(&input);
        let mut train = Train::default();

        let distance = train.travel(&rearranged);

        println!("rearranged distance: {distance}");
    }

    #[test]
    pub fn r_to_o_is_1() {
        let stops = try_waypoints("o").unwrap();
        let mut train = Train::default();

        let distance = train.travel(&stops);

        assert_eq!(1, distance);
    }

    #[test]
    pub fn r_to_y_is_2() {
        let stops = try_waypoints("y").unwrap();
        let mut train = Train::default();

        let distance = train.travel(&stops);

        assert_eq!(2, distance);
    }

    #[test]
    pub fn r_to_r_is_6() {
        let stops = try_waypoints("r").unwrap();
        let mut train = Train::default();

        let distance = train.travel(&stops);

        assert_eq!(6, distance);
    }
    #[test]
    pub fn v_to_r_is_1() {
        let stops = try_waypoints("rvr").unwrap();
        let mut train = Train::default();

        let distance = train.travel(&stops);

        assert_eq!(6 + 5 + 1, distance);
    }

    #[test]
    pub fn invalid_input_is_error() {
        let invalid_input = "x";
        let error = try_waypoints(invalid_input);

        assert_matches!(error, Err('x'));
    }

    #[test]
    pub fn rearrange_example() {
        let input = try_waypoints("vrvbvg").unwrap();
        let rearranged: String = day_2_rearranged(&input)
            .iter()
            .map(|w| w.to_char())
            .collect();

        assert_eq!("rvvvbg", &rearranged);
    }
}

static INPUT: &str = "vroryryvooyvvvgovvvvvvyroyvvgvggrggrvyvrgyovygogygorvgyvgoyvgoyovogvoovvoorogvvgooyyvvovooryoovooyvyyorvoovoogooovygvvvgoroooorgrvogggoyoyrvyggorvryvyyrvvyrrrygvorvrryygggygygyvgyvygygogrgooyvgyvgyrrovoogyggggoovoggogvrvvrrgyyorrogvgyvvvvrogovoygogorryyooryyvyvyyoggvrooyrgvorvorvvvogoovvovgyvrvyyggyvovggrvyrorryyorovogyogooorogoorgrvvoyryryyvoryvvryyyrygyvgvyyrovggvvryvvyvgvygyvyggroygogorovrvovgrvroovvgrvrvyoyggvyroorrvorogyvggvgogvvgyvryvvvyvovoooyyoyggvoryvyvvrvygvvvgrvvvygryyyoyrvoorrryygyyvvryvgovgrorvgyyvogrgyogoyovgvgvrrroggvvvgggvyryvgvygvrgvoooooovovrrvygvyyvrvvvvgovgrvrgovovvvvvryyvygrrygygryyrvvovrorvvvovogrovrggvygvvoyrrvvyovyoyvrvrvovroyyggrgoyrvyvgorvvyvvyvooygvyovoygyrvrgvvorrovrvrvyggryrvovgoogogyoyrvyyovgyrrvogygyygovrrvgvorrvroyoyrvyvroyrogrggvovyvovovgggvrgvvvgyoyovrorvgyygygvvvogygvyrggvvryvryyogvgoryyoggvgvovggyorryyoygvvryorogoyvoyvgvovyvvoogrgvyrgovvyogrvoovgygyryggrggvryryyrvygvrrggrgyyryvggovgvyoroorrrorvvvvvvrvyvgygvgyogoovyvvogoovogvvvroroyoggvorvogvyoogvrvvoovrvggrvroyyvygrovorvvvrgovvygvryovgvovyv";
