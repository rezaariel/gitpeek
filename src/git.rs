pub fn check_repo() {
    let mut repo_info = RepoInfo::new(String::from("reja"), String::from("main"), (100));
    println!("modul sudah terhubung");
    println!("{}", repo_info.summary());
}

pub struct RepoInfo {
    pub repo_nama: String,
    pub branch: String,
    pub commit_count: u32,
    pub is_clean: bool,
}

impl RepoInfo {
    pub fn summary(&self) -> String {
        format!("{} {}", self.repo_nama, self.branch)
    }

    pub fn new(repo_nama: String, branch: String, commit_count: u32) -> Self {
        Self {
            repo_nama,
            branch,
            commit_count,
            is_clean: true,
        }
    }

    pub fn mark_dirty(&mut self) {
        self.is_clean = false;
    }
}
