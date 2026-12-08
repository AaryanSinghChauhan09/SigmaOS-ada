#![forbid(unsafe_code)]
//! SigmaOS-ada — comprehensive Ada programming language component.
//!
//! Provides Ada language support including compiler integration,
//! package management, and runtime support.

use std::collections::HashMap;

/// Ada package
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AdaPackage {
    /// Package name
    pub name: String,
    /// Package specification
    pub spec: String,
    /// Package body
    pub body: String,
    /// Dependencies
    pub dependencies: Vec<String>,
    /// Compilation status
    pub compiled: bool,
    /// Object file path
    pub object_file: Option<String>,
    /// Library file path
    pub library_file: Option<String>,
}

/// Ada compilation unit
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CompilationUnit {
    /// Unit name
    pub name: String,
    /// Unit type (spec, body, subprogram)
    pub unit_type: UnitType,
    /// Source code
    pub source: String,
    /// Dependencies
    pub dependencies: Vec<String>,
    /// Compilation status
    pub status: CompilationStatus,
    /// Object file
    pub object_file: Option<String>,
    /// Errors
    pub errors: Vec<CompilationError>,
    /// Warnings
    pub warnings: Vec<CompilationWarning>,
}

/// Unit type
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum UnitType {
    /// Package specification
    PackageSpec,
    /// Package body
    PackageBody,
    /// Procedure
    Procedure,
    /// Function
    Function,
    /// Generic package
    GenericPackage,
    /// Generic subprogram
    GenericSubprogram,
}

/// Compilation status
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum CompilationStatus {
    /// Not compiled
    NotCompiled,
    /// Compiling
    Compiling,
    /// Compiled successfully
    Compiled,
    /// Compilation failed
    Failed,
}

/// Compilation error
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CompilationError {
    /// Error message
    pub message: String,
    /// Line number
    pub line: u32,
    /// Column number
    pub column: u32,
    /// Severity
    pub severity: ErrorSeverity,
}

/// Error severity
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum ErrorSeverity {
    /// Error
    Error,
    /// Warning
    Warning,
    /// Note
    Note,
}

/// Compilation warning
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CompilationWarning {
    /// Warning message
    pub message: String,
    /// Line number
    pub line: u32,
    /// Column number
    pub column: u32,
    /// Warning type
    pub warning_type: WarningType,
}

/// Warning type
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum WarningType {
    /// Unused variable
    UnusedVariable,
    /// Unused import
    UnusedImport,
    /// Deprecated feature
    Deprecated,
    /// Style violation
    StyleViolation,
    /// Potential bug
    PotentialBug,
}

/// Ada compiler
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AdaCompiler {
    /// Compiler name
    pub name: String,
    /// Compiler version
    pub version: String,
    /// Compiler path
    pub path: String,
    /// Compiler options
    pub options: Vec<String>,
    /// Include paths
    pub include_paths: Vec<String>,
    /// Library paths
    pub library_paths: Vec<String>,
    /// Compilation units
    compilation_units: HashMap<String, CompilationUnit>,
    /// Packages
    packages: HashMap<String, AdaPackage>,
    /// Statistics
    total_compilations: u64,
    /// Successful compilations
    successful_compilations: u64,
    /// Failed compilations
    failed_compilations: u64,
}

impl Default for AdaCompiler {
    fn default() -> Self {
        Self {
            name: "GNAT".into(),
            version: "13.2.0".into(),
            path: "/usr/bin/gcc".into(),
            options: vec!["-c".into(), "-O2".into()],
            include_paths: vec![],
            library_paths: vec![],
            compilation_units: HashMap::new(),
            packages: HashMap::new(),
            total_compilations: 0,
            successful_compilations: 0,
            failed_compilations: 0,
        }
    }
}

impl AdaCompiler {
    /// Create new Ada compiler
    pub fn new() -> Self {
        Self::default()
    }

    /// Create compiler with custom name
    pub fn with_name(name: String, version: String, path: String) -> Self {
        Self {
            name,
            version,
            path,
            ..Default::default()
        }
    }

    /// Add compilation unit
    pub fn add_compilation_unit(&mut self, unit: CompilationUnit) -> String {
        let name = unit.name.clone();
        self.compilation_units.insert(name.clone(), unit);
        name
    }

    /// Remove compilation unit
    pub fn remove_compilation_unit(&mut self, name: &str) -> bool {
        self.compilation_units.remove(name).is_some()
    }

    /// Get compilation unit
    pub fn get_compilation_unit(&self, name: &str) -> Option<&CompilationUnit> {
        self.compilation_units.get(name)
    }

    /// Get compilation unit mutably
    pub fn get_compilation_unit_mut(&mut self, name: &str) -> Option<&mut CompilationUnit> {
        self.compilation_units.get_mut(name)
    }

    /// Get all compilation units
    pub fn get_all_compilation_units(&self) -> Vec<&CompilationUnit> {
        self.compilation_units.values().collect()
    }

    /// Compile a compilation unit by invoking the configured compiler
    /// (`self.path`, default `gcc` with GNAT) on the unit's source.
    /// Returns true only when the compiler produced an object file.
    pub fn compile_unit(&mut self, name: &str) -> bool {
        let Some(unit) = self.compilation_units.get(name) else {
            return false;
        };
        let source = unit.source.clone();
        self.total_compilations += 1;
        if let Some(unit) = self.compilation_units.get_mut(name) {
            unit.status = CompilationStatus::Compiling;
            unit.errors.clear();
        }

        match self.compile_source(name, &source) {
            Ok(obj) => {
                if let Some(unit) = self.compilation_units.get_mut(name) {
                    unit.status = CompilationStatus::Compiled;
                    unit.object_file = Some(obj);
                }
                self.successful_compilations += 1;
                true
            }
            Err(e) => {
                if let Some(unit) = self.compilation_units.get_mut(name) {
                    unit.status = CompilationStatus::Failed;
                    unit.errors.push(CompilationError {
                        message: e.clone(),
                        line: 0,
                        column: 0,
                        severity: ErrorSeverity::Error,
                    });
                }
                self.failed_compilations += 1;
                false
            }
        }
    }

    /// Write `source` to a temp .adb file and run the compiler on it.
    /// Returns the produced object file path on success.
    fn compile_source(&self, name: &str, source: &str) -> Result<String, String> {
        let safe: String = name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let dir = std::env::temp_dir().join(format!("sigmaos-ada-{}-{}", std::process::id(), safe));
        std::fs::create_dir_all(&dir).map_err(|e| format!("tempdir: {e}"))?;
        let src = dir.join(format!("{safe}.adb"));
        let obj = dir.join(format!("{safe}.o"));
        std::fs::write(&src, source).map_err(|e| format!("write source: {e}"))?;

        let mut cmd = std::process::Command::new(&self.path);
        cmd.arg("-c").arg("-x").arg("ada");
        for inc in &self.include_paths {
            cmd.arg("-I").arg(inc);
        }
        for opt in &self.options {
            cmd.arg(opt);
        }
        cmd.arg("-o").arg(&obj).arg(&src);
        let out = cmd.output().map_err(|e| format!("{}: {e}", self.path))?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(format!(
                "compiler failed ({}): {}",
                out.status,
                stderr.trim()
            ));
        }
        if !obj.exists() {
            return Err("compiler exited successfully but produced no object file".into());
        }
        Ok(obj.to_string_lossy().into_owned())
    }

    /// Compile all units
    pub fn compile_all(&mut self) -> usize {
        let unit_names: Vec<String> = self.compilation_units.keys().cloned().collect();
        let mut success_count = 0;

        for name in unit_names {
            if self.compile_unit(&name) {
                success_count += 1;
            }
        }

        success_count
    }

    /// Add package
    pub fn add_package(&mut self, package: AdaPackage) -> String {
        let name = package.name.clone();
        self.packages.insert(name.clone(), package);
        name
    }

    /// Get package
    pub fn get_package(&self, name: &str) -> Option<&AdaPackage> {
        self.packages.get(name)
    }

    /// Get all packages
    pub fn get_all_packages(&self) -> Vec<&AdaPackage> {
        self.packages.values().collect()
    }

    /// Set compiler option
    pub fn set_option(&mut self, option: String) {
        if !self.options.contains(&option) {
            self.options.push(option);
        }
    }

    /// Remove compiler option
    pub fn remove_option(&mut self, option: &str) -> bool {
        if let Some(pos) = self.options.iter().position(|o| o == option) {
            self.options.remove(pos);
            true
        } else {
            false
        }
    }

    /// Add include path
    pub fn add_include_path(&mut self, path: String) {
        if !self.include_paths.contains(&path) {
            self.include_paths.push(path);
        }
    }

    /// Add library path
    pub fn add_library_path(&mut self, path: String) {
        if !self.library_paths.contains(&path) {
            self.library_paths.push(path);
        }
    }

    /// Get compiler statistics
    pub fn get_statistics(&self) -> CompilerStatistics {
        CompilerStatistics {
            total_compilations: self.total_compilations,
            successful_compilations: self.successful_compilations,
            failed_compilations: self.failed_compilations,
            success_rate: if self.total_compilations > 0 {
                self.successful_compilations as f64 / self.total_compilations as f64
            } else {
                0.0
            },
            total_units: self.compilation_units.len() as u64,
            compiled_units: self
                .compilation_units
                .values()
                .filter(|u| u.status == CompilationStatus::Compiled)
                .count() as u64,
            total_packages: self.packages.len() as u64,
        }
    }

    /// Export compiler data
    pub fn export_data(&self) -> CompilerExport {
        CompilerExport {
            compilation_units: self.compilation_units.values().cloned().collect(),
            packages: self.packages.values().cloned().collect(),
        }
    }

    /// Import compiler data
    pub fn import_data(&mut self, export: CompilerExport) {
        for unit in export.compilation_units {
            self.compilation_units.insert(unit.name.clone(), unit);
        }
        for package in export.packages {
            self.packages.insert(package.name.clone(), package);
        }
        // Recompute stats — counters are not part of the export.
        self.successful_compilations = self
            .compilation_units
            .values()
            .filter(|u| u.status == CompilationStatus::Compiled)
            .count() as u64;
        self.failed_compilations = self
            .compilation_units
            .values()
            .filter(|u| u.status == CompilationStatus::Failed)
            .count() as u64;
        self.total_compilations = self.successful_compilations + self.failed_compilations;
    }

    /// Persist compiler state as JSON.
    pub fn save_to(&self, path: &std::path::Path) -> anyhow::Result<()> {
        let json = serde_json::to_string_pretty(&self.export_data())?;
        std::fs::write(path, json)?;
        Ok(())
    }

    /// Load compiler state from JSON written by `save_to`.
    pub fn load_from(&mut self, path: &std::path::Path) -> anyhow::Result<bool> {
        if !path.exists() {
            return Ok(false);
        }
        let export: CompilerExport = serde_json::from_str(&std::fs::read_to_string(path)?)?;
        self.import_data(export);
        Ok(true)
    }
}

/// Compiler statistics
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CompilerStatistics {
    /// Total compilations
    pub total_compilations: u64,
    /// Successful compilations
    pub successful_compilations: u64,
    /// Failed compilations
    pub failed_compilations: u64,
    /// Success rate
    pub success_rate: f64,
    /// Total units
    pub total_units: u64,
    /// Compiled units
    pub compiled_units: u64,
    /// Total packages
    pub total_packages: u64,
}

/// Compiler export data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CompilerExport {
    /// Compilation units
    pub compilation_units: Vec<CompilationUnit>,
    /// Packages
    pub packages: Vec<AdaPackage>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A compiler double: shell script that honors `-o <path>` by
    /// creating the file and exiting 0. Exercises the real argv plumbing
    /// of compile_source without needing GNAT installed.
    fn fake_cc() -> String {
        let path = std::env::temp_dir().join(format!(
            "sigmaos-ada-fakecc-{}-{:?}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::write(
            &path,
            "#!/bin/sh\nwhile [ $# -gt 0 ]; do\n  if [ \"$1\" = \"-o\" ]; then shift; : > \"$1\"; fi\n  shift\ndone\nexit 0\n",
        )
        .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        path.to_string_lossy().into_owned()
    }

    #[test]
    fn test_unit_type() {
        let types = [
            UnitType::PackageSpec,
            UnitType::PackageBody,
            UnitType::Procedure,
            UnitType::Function,
            UnitType::GenericPackage,
            UnitType::GenericSubprogram,
        ];
        assert_eq!(types.len(), 6);
    }

    #[test]
    fn test_compilation_status() {
        let statuses = [
            CompilationStatus::NotCompiled,
            CompilationStatus::Compiling,
            CompilationStatus::Compiled,
            CompilationStatus::Failed,
        ];
        assert_eq!(statuses.len(), 4);
    }

    #[test]
    fn test_error_severity() {
        let severities = [
            ErrorSeverity::Error,
            ErrorSeverity::Warning,
            ErrorSeverity::Note,
        ];
        assert_eq!(severities.len(), 3);
    }

    #[test]
    fn test_warning_type() {
        let types = [
            WarningType::UnusedVariable,
            WarningType::UnusedImport,
            WarningType::Deprecated,
            WarningType::StyleViolation,
            WarningType::PotentialBug,
        ];
        assert_eq!(types.len(), 5);
    }

    #[test]
    fn test_compilation_unit_creation() {
        let unit = CompilationUnit {
            name: "test_package".into(),
            unit_type: UnitType::PackageSpec,
            source: "package Test_Package is\nend Test_Package;".into(),
            dependencies: vec![],
            status: CompilationStatus::NotCompiled,
            object_file: None,
            errors: vec![],
            warnings: vec![],
        };

        assert_eq!(unit.name, "test_package");
        assert_eq!(unit.unit_type, UnitType::PackageSpec);
        assert_eq!(unit.status, CompilationStatus::NotCompiled);
    }

    #[test]
    fn test_compiler_creation() {
        let compiler = AdaCompiler::new();
        assert_eq!(compiler.name, "GNAT");
        assert_eq!(compiler.get_statistics().total_compilations, 0);
    }

    #[test]
    fn test_add_compilation_unit() {
        let mut compiler = AdaCompiler::new();

        let unit = CompilationUnit {
            name: "test".into(),
            unit_type: UnitType::PackageSpec,
            source: "package Test is\nend Test;".into(),
            dependencies: vec![],
            status: CompilationStatus::NotCompiled,
            object_file: None,
            errors: vec![],
            warnings: vec![],
        };

        compiler.add_compilation_unit(unit);
        assert_eq!(compiler.get_all_compilation_units().len(), 1);
        assert!(compiler.get_compilation_unit("test").is_some());
    }

    #[test]
    fn test_compile_unit() {
        let mut compiler = AdaCompiler::new();
        compiler.path = fake_cc();

        let unit = CompilationUnit {
            name: "test".into(),
            unit_type: UnitType::PackageSpec,
            source: "package Test is\nend Test;".into(),
            dependencies: vec![],
            status: CompilationStatus::NotCompiled,
            object_file: None,
            errors: vec![],
            warnings: vec![],
        };

        compiler.add_compilation_unit(unit);
        assert!(compiler.compile_unit("test"));
        assert_eq!(
            compiler.get_compilation_unit("test").unwrap().status,
            CompilationStatus::Compiled
        );
    }

    #[test]
    fn test_compile_all() {
        let mut compiler = AdaCompiler::new();
        compiler.path = fake_cc();

        // Add multiple units
        for i in 0..3 {
            let unit = CompilationUnit {
                name: format!("test{}", i),
                unit_type: UnitType::PackageSpec,
                source: format!("package Test{} is\nend Test{};", i, i),
                dependencies: vec![],
                status: CompilationStatus::NotCompiled,
                object_file: None,
                errors: vec![],
                warnings: vec![],
            };
            compiler.add_compilation_unit(unit);
        }

        let compiled = compiler.compile_all();
        assert_eq!(compiled, 3);
    }

    #[test]
    fn test_add_package() {
        let mut compiler = AdaCompiler::new();

        let package = AdaPackage {
            name: "test_package".into(),
            spec: "package Test_Package is\nend Test_Package;".into(),
            body: "package body Test_Package is\nend Test_Package;".into(),
            dependencies: vec![],
            compiled: false,
            object_file: None,
            library_file: None,
        };

        compiler.add_package(package);
        assert!(compiler.get_package("test_package").is_some());
    }

    #[test]
    fn test_compiler_options() {
        let mut compiler = AdaCompiler::new();

        compiler.set_option("-O3".into());
        compiler.set_option("-gnata".into());

        assert!(compiler.options.contains(&"-O3".to_string()));
        assert!(compiler.options.contains(&"-gnata".to_string()));

        compiler.remove_option("-O3");
        assert!(!compiler.options.contains(&"-O3".to_string()));
    }

    #[test]
    fn test_include_library_paths() {
        let mut compiler = AdaCompiler::new();

        compiler.add_include_path("/usr/include/ada".into());
        compiler.add_library_path("/usr/lib/ada".into());

        assert!(compiler
            .include_paths
            .contains(&"/usr/include/ada".to_string()));
        assert!(compiler.library_paths.contains(&"/usr/lib/ada".to_string()));
    }

    #[test]
    fn test_compiler_statistics() {
        let mut compiler = AdaCompiler::new();
        compiler.path = fake_cc();

        let unit = CompilationUnit {
            name: "test".into(),
            unit_type: UnitType::PackageSpec,
            source: "package Test is\nend Test;".into(),
            dependencies: vec![],
            status: CompilationStatus::NotCompiled,
            object_file: None,
            errors: vec![],
            warnings: vec![],
        };

        compiler.add_compilation_unit(unit);
        compiler.compile_unit("test");

        let stats = compiler.get_statistics();
        assert_eq!(stats.total_compilations, 1);
        assert_eq!(stats.successful_compilations, 1);
        assert_eq!(stats.success_rate, 1.0);
    }

    #[test]
    fn test_export_import() {
        let mut compiler = AdaCompiler::new();

        let unit = CompilationUnit {
            name: "test".into(),
            unit_type: UnitType::PackageSpec,
            source: "package Test is\nend Test;".into(),
            dependencies: vec![],
            status: CompilationStatus::Compiled,
            object_file: Some("test.o".into()),
            errors: vec![],
            warnings: vec![],
        };

        compiler.add_compilation_unit(unit);

        let export = compiler.export_data();

        let mut compiler2 = AdaCompiler::new();
        compiler2.import_data(export);

        assert_eq!(compiler2.get_all_compilation_units().len(), 1);
        assert!(compiler2.get_compilation_unit("test").is_some());
    }
}
