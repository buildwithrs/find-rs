use clap::Parser;
use find_rs::{Filter, Options, walk_dir};
use std::path::Path;
use uzers::get_user_by_name;
fn main() -> Result<(), String> {
    match get_user_by_name("alexz") {
        Some(user) => println!("Found user #{}", user.uid()),
        None => println!("User not found"),
    }

    let opts = Options::parse();
    println!("find-rs options: {:?}", opts);

    let filter = Filter::from_options(&opts)?;
    println!("filter: {:?}", filter);

    let roots = if opts.paths.is_empty() {
        vec![Path::new(".")]
    } else {
        opts.paths.iter().map(|p| Path::new(p)).collect()
    };

    for root in roots {
        println!("searching {root:?}");
        match walk_dir(root, &opts, &filter) {
            Ok(_) => {}
            Err(e) => eprintln!("find error: {e}"),
        }
    }
    Ok(())
}
