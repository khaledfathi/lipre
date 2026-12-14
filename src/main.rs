use lipre::cli;
use std::process::exit;

const EXIT_FAIL_CODE: i32 = 1;

fn main() {
    match cli::run() {
        Ok(permision_result) => {
            println!(
                "Permissions : {} = Numeric : {}",
                permision_result.text_value, permision_result.number_value
            );
        }
        Err(error) => {
            eprintln!("Error : {error}");
            exit(EXIT_FAIL_CODE);
        }
    }
}
