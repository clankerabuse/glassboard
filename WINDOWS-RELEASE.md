# Distributing Glassboard for Windows

Run `powershell.exe -NoProfile -File scripts/package-windows.ps1` from
the repository root on Windows x64 with Rust MSVC and the Windows SDK.
The script builds the locked release and writes a standalone EXE, portable ZIP, unsigned
MSIX, and SHA-256 checksums to `dist`. The default identity is for previews.
Increment the Cargo version before packaging an update.

## Microsoft Store

1. Register as a Windows developer at [Partner Center](https://partner.microsoft.com/dashboard).
   Complete account verification. In Apps and games choose New product → App,
   select MSIX if prompted, and reserve an available name. Under Product
   management → Product identity, copy Package/Identity/Name,
   Package/Identity/Publisher (including CN=), and Package/Properties/PublisherDisplayName
   in that order. Do not substitute your Store ID or package family name.
2. Build with the exact values from Partner Center. Replace the example
   arguments below before running the command.

   ```powershell
   .\scripts\package-windows.ps1 -Identity 'PACKAGE_NAME' -Publisher 'CN=PUBLISHER_ID' -PublisherName 'DISPLAY_NAME'
   ```

3. Start a new submission and complete pricing, availability, properties, age ratings, the listing, screenshots, support contact, privacy details and
   certification notes. Explain that Glassboard uses full trust for a native
   Win32 drawing overlay, mouse input and local board storage. Keep the
   package identity stable across updates.
4. On Packages, upload the rebuilt dist/*-unsigned.msix with the assigned identity. Resolve validation errors. Submit the MSIX through Partner Center for certification and Store signing.
   Try installation, update, board persistence, and removal on a clean
   Windows account before broad rollout. Back up existing boards first and
   check whether the packaged app sees the portable app's data.

## Direct downloads

1. Choose the public publisher identity first. On an individual account your
   verified personal name may appear. Check [Artifact Signing eligibility and setup](https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart).
   In Azure register Microsoft.CodeSigning, create an Artifact Signing account,
   complete **Public Trust** identity validation, then create a **Public Trust**
   certificate profile. Assign the signing user the Artifact Signing Certificate
   Profile Signer role on that profile. If ineligible, use a public code signing
   certificate from a trusted CA and its signing tools instead.
2. Follow [Microsoft's SignTool integration](https://learn.microsoft.com/en-us/azure/trusted-signing/how-to-signing-integrations)
   for the x64 client, runtime and Azure CLI. Run `az login` as the authorized
   user. Create a local metadata file outside the repository, replacing each
   value with the regional endpoint and resource names from Azure.

   ```json
   {
     "Endpoint": "https://YOUR-REGION.codesigning.azure.net/",
     "CodeSigningAccountName": "YOUR-ACCOUNT",
     "CertificateProfileName": "YOUR-PROFILE"
   }
   ```

3. From the project root, substitute your actual paths and run:

   ```powershell
   .\scripts\package-windows.ps1 -SigningDlib 'C:\Signing\x64\Azure.CodeSigning.Dlib.dll' -SigningMetadata 'C:\Signing\metadata.json'
   Get-AuthenticodeSignature .\dist\Glassboard-0.1.0-win-x64.exe | Format-List Status,SignerCertificate,TimeStamperCertificate
   ```

   The script signs and timestamps the staged EXE and verifies it before
   packaging. Require Valid and the expected publisher and timestamp. The
   MSIX container still needs Store signing. The default build without signing
   arguments creates unsigned previews. Do not mix those files with signed ones.
4. Commit the release sources including Cargo.lock, branding assets, build.rs,
   and scripts. Push the release commit to GitHub. The current work is on
   rust-windows-native. Tag that commit, not the Python branch. For updates
   use a new version in Cargo.toml, regenerate Cargo.lock with cargo build,
   and use the matching tag and filenames.
5. In [GitHub Releases](https://github.com/clankerabuse/glassboard/releases/new)
   choose the matching tag (e.g. v0.1.0), target the release commit, and draft
   a release. Attach the signed EXE and ZIP. Generate a separate digest for
   only those two public files and attach it as well:

   ```powershell
   Get-FileHash .\dist\Glassboard-0.1.0-win-x64.exe, .\dist\Glassboard-0.1.0-win-x64.zip -Algorithm SHA256 |
     ForEach-Object { "$($_.Hash)  $(Split-Path $_.Path -Leaf)" } |
     Set-Content .\dist\SHA256SUMS.txt -Encoding ASCII
   ```

6. Include the publisher name, x64 requirement, release notes, support link,
   and Store link. Check the signed files on a clean Windows machine, then
   publish. Keep using the same verified identity. Signatures establish
   authorship and integrity but cannot guarantee warning-free downloads.

See Microsoft's [MSIX signing guide](https://learn.microsoft.com/en-us/windows/msix/package/sign-msix-package-guide)
and [SmartScreen guidance](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation).
