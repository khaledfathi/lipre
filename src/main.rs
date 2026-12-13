//command line 'lipre'
//lipre <rwxrwxrwx or 731>
//options -h -v
//result rwxrwxrwx 777

use lipre::cli;
use std::{env::args, process::exit};

fn main() {
    let args: Vec<String> = args().collect();
    match cli::run(&args) {
        Ok(permision_result) => {
            println!(
                "Value of {} = {}",
                permision_result.text_value, permision_result.number_value
            );
        }
        Err(error) => {
            eprintln!("Error : {error}");
            exit(cli::EXIT_FAIL_CODE);
        }
    }
}
