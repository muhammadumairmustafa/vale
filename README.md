# Vale download site

The static site in this folder is published from the root of the gh-pages branch of muhammadumairmustafa/vale. The browser source lives on main. No build step, third-party scripts or analytics are required.

Extract the entire folder. Open index.html or run `python -m http.server 3000` from this folder and visit http://localhost:3000. Keep the file names and paths intact.

## Release provenance

The two Windows downloads and benchmark data are for Vale 0.4.0 at commit 7760a97520b8a652af22239d55b92ed351f83002. GitHub Actions run https://github.com/muhammadumairmustafa/vale/actions/runs/51101623886 built the unsigned x64 packages. Run `sha256sum -c SHA256SUMS.txt` inside downloads to verify both. On Windows, use Get-FileHash and compare each hash with downloads/SHA256SUMS.txt.

When updating Vale, replace both packages, regenerate their checksums, update the version, size, platform, previews and benchmark data, verify links and push the site to gh-pages. GitHub Pages serves the site at https://muhammadumairmustafa.github.io/vale/ when enabled. To host elsewhere, update the social image URL.

## Credits

Vale logo and browser screenshots from the Vale project. Screenshots show test pages and sample memory values. The alpine background was generated for this site. Inter and Instrument Serif are distributed under the SIL Open Font License. Both license files are included in assets. Third-party product names and icons identify the corresponding products and do not imply endorsement. Vale's Windows packages contain their own license notices.
