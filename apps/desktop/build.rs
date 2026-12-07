fn main() {
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set_manifest_file("kinora.exe.manifest");
        res.compile().expect("embed Windows manifest");
    }
}
