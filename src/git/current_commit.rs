use crate::git::git_repo_path;

/// Gets the current commit hash of the current working directory, if there is one
pub fn current_commit_hash() -> Option<String> {
    let git_repo = git_repo_path()?;

    let head = std::fs::read_to_string(git_repo.join("HEAD")).expect("cannot read git repo `HEAD`");
    let r#ref = match head.strip_prefix("ref: ") {
        Some(r#ref) => r#ref.trim(),
        None => return Some(head.trim().to_string()),
    };

    let ref_path = git_repo.join(r#ref);
    if ref_path.exists() {
        return Some(
            std::fs::read_to_string(git_repo.join(ref_path))
                .expect("cannot read branch ref")
                .trim()
                .to_string(),
        );
    }

    let packed_refs =
        std::fs::read_to_string(git_repo.join("packed-refs")).expect("cannot read packed-refs");

    for line in packed_refs.lines() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }

        if let Some((hash, reference)) = line.split_once(' ') {
            if reference == r#ref {
                return Some(hash.to_string());
            }
        }
    }

    panic!("cannot find current commit hash");
}
