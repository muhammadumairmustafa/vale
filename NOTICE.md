# Vale 0.2.1 notices

Vale is an independent browser project. Google, Microsoft, and the other companies represented by shortcut icons have no affiliation with this release. Product names and marks belong to their owners.

## Runtime and implementation

The x64 GNU build ships Microsoft WebView2Loader.dll 1.0.3800.47, provided via webview2-com-sys 0.39.1. The file matches the x64 loader in the corresponding Microsoft.Web.WebView2 NuGet package. The Evergreen WebView2 Runtime is installed and serviced separately by Microsoft. Review the [runtime terms](https://developer.microsoft.com/microsoft-edge/webview2/) before deployment. The MSVC build uses the SDK's static loader.

The licenses directory includes Microsoft WebView2 notices, Bill Avery's webview2-rs MIT license, Rust dependency notices, LLVM and NSIS licenses. Source distributions keep these in docs/licenses. Rust standard library licensing is documented at https://www.rust-lang.org/policies/licenses.

## New tab artwork

These photos were obtained from Unsplash under the [Unsplash License](https://unsplash.com/license).

- [Summit, mountain landscape](https://images.unsplash.com/photo-1506905925346-21bda4d32df4)
- [Starlight, night sky](https://images.unsplash.com/photo-1519681393784-d120267933ba)

The supplied Google search identifier comes from https://www.google.com/images/branding/googlelogo/2x/googlelogo_color_272x92dp.png. Google product shortcut icons come from https://ssl.gstatic.com/images/branding/product/2x/ for Gmail, Drive, Docs and Calendar. Other website shortcut icons were obtained through https://www.google.com/s2/favicons for the domains named in ui/art. They identify actual destinations. Review branding permissions before public redistribution. The Vale icon, alpine setup illustration and browser controls are original to this project.
