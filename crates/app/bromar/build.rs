/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:32:15.292227
+ Revised: 	2026/12/28 00:32:15.292227
*/

//! Gives the Windows program its icon, its name and its version, which it takes from the manifest.

const ICON: &str = "../../../assets/brand/bromar.ico";

fn main() {
    println!("cargo:rerun-if-changed={ICON}");
    if std::env::var_os("CARGO_CFG_WINDOWS").is_none() || !cfg!(windows) {
        return;
    }
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon(ICON);
    resource.set("ProductName", "Bromar").set("FileDescription", "Bromar");
    resource.set("CompanyName", "Breren");
    if let Err(error) = resource.compile() {
        println!("cargo:warning=the icon could not be added: {error}");
    }
}
