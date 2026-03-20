use anyhow::{Context, Result, anyhow};
use serde::{Deserialize, Serialize};
use std::process::Stdio;
use tokio::process::Command;

/// Interface for interacting with Nix
pub struct NixInterface {
    nix_binary: String,
}

impl NixInterface {
    /// Create a new Nix interface
    pub fn new() -> Result<Self> {
        // Find the nix binary
        let nix_binary = which::which("nix")
            .context("Nix binary not found in PATH")?
            .to_string_lossy()
            .to_string();

        tracing::info!("Using Nix binary at: {}", nix_binary);

        Ok(Self { nix_binary })
    }

    /// Query available games from nixpkgs
    pub async fn query_nixpkgs_games(&self) -> Result<Vec<NixPackage>> {
        tracing::info!("Querying nixpkgs for games...");

        let output = Command::new(&self.nix_binary)
            .args([
                "eval",
                "--json",
                "nixpkgs#legacyPackages.x86_64-linux.games",
                "--apply",
                "builtins.attrNames",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await
            .context("Failed to execute nix command")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow!("Nix command failed: {}", stderr));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let game_names: Vec<String> =
            serde_json::from_str(&stdout).context("Failed to parse nix output")?;

        tracing::info!("Found {} games in nixpkgs", game_names.len());

        // Convert to NixPackage structs
        let packages = game_names
            .into_iter()
            .map(|name| NixPackage {
                attr_path: format!("nixpkgs#legacyPackages.x86_64-linux.games.{}", name),
                name: name.clone(),
                pname: name,
                version: None,
                description: None,
            })
            .collect();

        Ok(packages)
    }

    /// Get detailed information about a package
    pub async fn get_package_info(&self, attr_path: &str) -> Result<PackageInfo> {
        tracing::debug!("Getting package info for: {}", attr_path);

        let output = Command::new(&self.nix_binary)
            .args([
                "eval",
                "--json",
                attr_path,
                "--apply",
                r#"pkg: {
                    pname = pkg.pname or pkg.name or "unknown";
                    version = pkg.version or "unknown";
                    description = pkg.meta.description or null;
                    homepage = pkg.meta.homepage or null;
                    license = if pkg.meta ? license then
                        (if builtins.isList pkg.meta.license
                         then builtins.concatStringsSep ", " (map (l: l.spdxId or l.shortName or "unknown") pkg.meta.license)
                         else pkg.meta.license.spdxId or pkg.meta.license.shortName or "unknown")
                        else null;
                }"#,
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await
            .context("Failed to execute nix command")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow!("Nix command failed: {}", stderr));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let info: PackageInfo =
            serde_json::from_str(&stdout).context("Failed to parse package info")?;

        Ok(info)
    }

    /// Install a package using nix profile
    pub async fn install_package(&self, attr_path: &str) -> Result<String> {
        tracing::info!("Installing package: {}", attr_path);

        let output = Command::new(&self.nix_binary)
            .args(["profile", "install", attr_path])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await
            .context("Failed to execute nix profile install")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow!("Installation failed: {}", stderr));
        }

        // Get the store path of the installed package
        let store_path = self.get_store_path(attr_path).await?;

        tracing::info!("Package installed successfully: {}", store_path);

        Ok(store_path)
    }

    /// Remove a package using nix profile
    pub async fn remove_package(&self, attr_path: &str) -> Result<()> {
        tracing::info!("Removing package: {}", attr_path);

        let output = Command::new(&self.nix_binary)
            .args(["profile", "remove", attr_path])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await
            .context("Failed to execute nix profile remove")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow!("Removal failed: {}", stderr));
        }

        tracing::info!("Package removed successfully");

        Ok(())
    }

    /// Get the store path for a package
    pub async fn get_store_path(&self, attr_path: &str) -> Result<String> {
        let output = Command::new(&self.nix_binary)
            .args(["eval", "--raw", attr_path, "--apply", "builtins.toString"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await
            .context("Failed to get store path")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow!("Failed to get store path: {}", stderr));
        }

        let store_path = String::from_utf8(output.stdout)
            .context("Invalid UTF-8 in store path")?
            .trim()
            .to_string();

        Ok(store_path)
    }

    /// List installed packages in the current profile
    pub async fn list_installed(&self) -> Result<Vec<InstalledPackage>> {
        tracing::debug!("Listing installed packages");

        let output = Command::new(&self.nix_binary)
            .args(["profile", "list", "--json"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await
            .context("Failed to list installed packages")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow!("Failed to list packages: {}", stderr));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let installed: InstalledPackagesResponse =
            serde_json::from_str(&stdout).context("Failed to parse installed packages")?;

        let packages = installed.elements.into_values().collect();

        Ok(packages)
    }
}

impl Default for NixInterface {
    fn default() -> Self {
        Self::new().expect("Failed to initialize Nix interface")
    }
}

/// Represents a Nix package
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NixPackage {
    pub attr_path: String,
    pub name: String,
    pub pname: String,
    pub version: Option<String>,
    pub description: Option<String>,
}

/// Detailed package information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageInfo {
    pub pname: String,
    pub version: String,
    pub description: Option<String>,
    pub homepage: Option<String>,
    pub license: Option<String>,
}

/// Installed package information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledPackage {
    #[serde(rename = "storePaths")]
    pub store_paths: Vec<String>,
    pub priority: Option<i32>,
}

#[derive(Debug, Deserialize)]
struct InstalledPackagesResponse {
    elements: std::collections::HashMap<String, InstalledPackage>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_nix_interface_creation() {
        let nix = NixInterface::new();
        assert!(nix.is_ok(), "Should be able to create NixInterface");
    }

    #[tokio::test]
    #[ignore] // This test requires network access
    async fn test_query_nixpkgs_games() {
        let nix = NixInterface::new().unwrap();
        let games = nix.query_nixpkgs_games().await;
        assert!(games.is_ok(), "Should be able to query games");
        let games = games.unwrap();
        assert!(!games.is_empty(), "Should find some games");
    }
}
