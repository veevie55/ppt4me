# Google OAuth Branding and Search Console setup

The browser app is hosted at https://veevie55.github.io/ppt4me/. The web build includes the homepage, privacy policy, terms, Google site-verification meta tag, and the HTML verification file supplied by the owner.

## Branding fields

| Google Auth Platform field | Value |
| --- | --- |
| App name | ppt4Me |
| User support email | envoccbr@gmail.com |
| Application home page | https://veevie55.github.io/ppt4me/about.html |
| Application privacy policy link | https://veevie55.github.io/ppt4me/privacy.html |
| Application terms of service link | https://veevie55.github.io/ppt4me/terms.html |
| Authorized domain | `veevie55.github.io` only if Google accepts it as verified; otherwise use a custom domain you control |
| App logo | [Download the 512 × 512 PNG](https://raw.githubusercontent.com/veevie55/ppt4me/main/assets/app-icon/hicolor/512x512/apps/ai.storyteller.deckcraft.png) |

Use a developer contact email that the project owner monitors. Google requires the same Google account to own or edit the Cloud project and the Search Console property. The About page is the better homepage because it describes the app and visibly links to its privacy policy and terms; the root URL is the WebAssembly app canvas.

The previous branding attempt flagged `/about.html` as unregistered. Verify the Search Console URL-prefix property `https://veevie55.github.io/ppt4me/` with the supplied HTML file or meta tag using the Cloud project owner/editor account; that property covers URLs under the prefix, including `/about.html`. Keep the proof file in the site and wait the 24 hours requested by Google before resubmitting branding.

Google's separate Authorized Domains check may require a DNS-verified Domain property. GitHub Pages currently has no custom domain configured for this repository, so `github.io` may not be verifiable as a domain you control. If Google rejects it, use a custom domain whose DNS you control, point it to GitHub Pages, and update the OAuth homepage, privacy/terms URLs, authorized domain, and OAuth client origin to that domain.

The logo file is a 512 × 512 PNG (19,916 bytes), so it fits the branding page's square-image and 1 MB upload limits.

## Verify the GitHub Pages URL

The supplied verification methods target https://veevie55.github.io/ppt4me/:

- The Google verification meta tag is in apps/deckcraft-web/index.html.
- The supplied google923cdbf43cd17f7a.html file is copied to the deployed site root.

After the updated site is deployed, open the Search Console property for the exact URL prefix above and select **Verify**. Keep the verification file in the site so ownership remains verified. Once ownership is confirmed, wait 24 hours before requesting branding re-verification, as Google requests.

## OAuth access and publishing

The app uses the public OAuth client ID entered in ppt4Me Preferences; do not put a client secret in the app or repository. Configure the Google client with the web app's origin, https://veevie55.github.io. Google Drive access is requested only when the user selects a cloud operation.

The screenshot shows the app in **Testing**. In that state, only configured test users can authorize it. Publishing to production is a separate Google Cloud action; Google may require app verification for the Drive scopes used by ppt4Me. Adding website links or verifying the domain does not change the testing or verification status.
