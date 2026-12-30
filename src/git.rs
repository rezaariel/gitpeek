use std::process::Command;

pub fn check_repo() {
    let mut repo_info = RepoInfo::new(
        String::from("reja"),
        String::from(get_current_branch()),
        get_commit_count(),
    );
    if !is_repo_clean() {
        repo_info.mark_dirty();
    }
    println!("modul sudah terhubung");
    println!("{}", repo_info.summary());
}

pub fn get_current_branch() -> String {
    let output = Command::new("git")
        .args(["branch", "--show-current"])
        .output()
        .expect("gagal menjalankan git");
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

pub fn get_commit_count() -> u32 {
    let output = Command::new("git")
        .args(["rev-list", "--count", "HEAD"])
        .output()
        .expect("gagal menjalankan git");
    String::from_utf8_lossy(&output.stdout)
        .trim()
        .to_string()
        .parse()
        .unwrap_or(0)
}

pub fn is_repo_clean() -> bool {
    let output = Command::new("git")
        .args(["status", "--porcelain"])
        .output()
        .expect("gagal menjalankan git");
    String::from_utf8_lossy(&output.stdout).trim().is_empty()
}

pub struct RepoInfo {
    pub repo_nama: String,
    pub branch: String,
    pub commit_count: u32,
    pub is_clean: bool,
}

impl RepoInfo {
    pub fn summary(&self) -> String {
        let status = if self.is_clean { "clean" } else { "dirty" };
        format!(
            "{} {} {} {}",
            self.repo_nama, self.branch, self.commit_count, status
        )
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
