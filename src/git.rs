pub fn check_repo() {
    let repo_name: &str = "Nama Repo";
    let mut commit_count: u32 = 10;
    let commit_count: u32 = 11;
    let is_clean: bool = true;
    println!("modul sudah terhubung");
    println!("{} {} {}", repo_name, commit_count, is_clean)
}

pub struct RepoInfo {
    pub repo_name: String,
    pub branch: String,
    pub commit_count: u32,
    pub is_clean: bool,
}

impl RepoInfo {
    pub fn summary(&self) -> String {
        format!("{} {}", self.repo_name, self.branch)
    }
}
