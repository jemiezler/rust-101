#[path = "control_flow.rs"]
mod control_flow;
#[path = "data_type.rs"]
mod data_type;
#[path = "function.rs"]
mod function;
#[path = "loop.rs"]
mod loop_results;
#[path = "operation.rs"]
mod operation;
#[path = "variable.rs"]
mod variable;

use crate::control_flow::control_flow;
use crate::data_type::data_type;
use crate::function::function;
use crate::loop_results::loop_results;
use crate::operation::operation;
use crate::variable::variable;

fn main() {
    println!("Hello, world!");
    variable();
    data_type();
    operation();
    function();
    control_flow(3 as f32);
    loop_results(5);
}
