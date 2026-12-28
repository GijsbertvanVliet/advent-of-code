mod common;
mod day_one;
mod day_two;
mod day_three;
mod day_four;
mod day_five;
mod day_six;
mod day_seven;
mod day_eight;
mod day_nine_a;
pub mod day_nine_b;

use crate::day_one::get_password;
use crate::day_two::get_invalids_in_range;
use crate::day_three::get_banks;
use crate::day_four::count_rolls_of_paper;
use crate::day_five::count_fresh_items;
use crate::day_six::get_total_sum;
use crate::day_seven::count_beam_splitters;
use crate::day_eight::count_junctions;
use crate::day_nine_a::get_largest_area;
use crate::day_nine_b::get_largest_contained_area;

fn main() {
    // get_password();
    // get_invalids_in_range();
    // get_banks();
    // count_rolls_of_paper();
    // count_fresh_items();
    // get_total_sum();
    // count_beam_splitters();
    // count_junctions();
    // get_largest_area();
    get_largest_contained_area();
}
