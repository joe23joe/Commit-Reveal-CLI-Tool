when creating the id make sure that is unique
when starting the system for commit all commits should be also uploaded into the system
make the check that the id exisits
let lookup_id = 42;

match commits.get(&lookup_id) {
    Some(commit) => println!("Commit for id {}: {}", lookup_id, commit),
    None => println!("No commit found for id {}", lookup_id),
}