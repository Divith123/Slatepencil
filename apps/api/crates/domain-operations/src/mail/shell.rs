//! The page every composition sits on: the wordmark above, a white 640 px card, the footer below.

use super::{
    assets_data::{WORDMARK_SIZE, color},
    blocks::{CID_WORDMARK, escape_html, footer, row, spacer, table},
    content::Content,
};

const HEAD: &str = "<meta charset=\"utf-8\">
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">
<meta http-equiv=\"X-UA-Compatible\" content=\"IE=edge\">
<meta name=\"x-apple-disable-message-reformatting\">
<meta name=\"format-detection\" content=\"telephone=no,address=no,email=no,date=no,url=no\">
<meta name=\"color-scheme\" content=\"light only\">
<meta name=\"supported-color-schemes\" content=\"light only\">
<link href=\"https://fonts.googleapis.com/css2?family=Noto+Sans:wght@400;500;600;700&amp;display=swap\" rel=\"stylesheet\">
<!--[if mso]><xml><o:OfficeDocumentSettings><o:AllowPNG/><o:PixelsPerInch>96</o:PixelsPerInch></o:OfficeDocumentSettings></xml><![endif]-->
<style>
  html,body{margin:0!important;padding:0!important;font-family:'Noto Sans'}
  *{-ms-text-size-adjust:100%;-webkit-text-size-adjust:100%}
  table,td{mso-table-lspace:0!important;mso-table-rspace:0!important}
  img{-ms-interpolation-mode:bicubic}
  a{text-decoration:none}
  .btn:hover{background:@HOVER@!important}
  .btn:focus-visible{outline:2px solid @ACCENT@;outline-offset:1px}
  @media screen and (max-width:639px){
    .email-container{width:100%!important}
    .stack{display:block!important;width:100%!important;max-width:100%!important;box-sizing:border-box}
    .stack-center{text-align:center!important}
    .h1{font-size:32px!important;line-height:36px!important}
    .digit{width:40px!important;height:56px!important;font-size:28px!important;line-height:56px!important}
    .gap{width:4px!important}
    .arrow{display:none!important}
    .hide{display:none!important}
  }
</style>";

/// Wraps the rows of a composition in the page.
pub(super) fn shell(content: &Content, rows: &str) -> String {
    let (width, height) = WORDMARK_SIZE;
    let head = HEAD
        .replace("@HOVER@", color::ACCENT_SOLID_HOVER)
        .replace("@ACCENT@", color::ACCENT);
    let frame = table(
        &[
            spacer(36),
            row(
                &format!(
                    "<a href=\"{}\" style=\"text-decoration:none;\"><img src=\"cid:{CID_WORDMARK}\" width=\"{width}\" height=\"{height}\" alt=\"Slatepencil\" style=\"display:block;margin:0 auto;border:0;width:{width}px;height:auto;\"></a>",
                    escape_html(&content.home_url)
                ),
                "text-align:center;",
            ),
            spacer(16),
            row(
                &table(
                    rows,
                    "width=\"100%\"",
                    &format!("width:100%;background:{};", color::CARD),
                ),
                &format!("background:{};", color::CARD),
            ),
            footer(&content.home_url, content.year),
        ]
        .concat(),
        "class=\"email-container\" width=\"640\" align=\"center\"",
        "width:640px;max-width:640px;margin:0 auto;",
    );
    let page = color::PAGE;
    format!(
        "<!doctype html>
<html lang=\"en\" xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:v=\"urn:schemas-microsoft-com:vml\" xmlns:o=\"urn:schemas-microsoft-com:office:office\">
<head>
{head}
<title>{}</title>
</head>
<body data-scene=\"{}\" style=\"margin:0;padding:0;background:{page};\">
<div style=\"display:none;max-height:0;overflow:hidden;mso-hide:all;opacity:0;font-size:1px;line-height:1px;color:{page};\">{}{}</div>
<table role=\"presentation\" width=\"100%\" cellpadding=\"0\" cellspacing=\"0\" border=\"0\" bgcolor=\"{page}\" style=\"background:{page};\">
<tr><td align=\"center\" bgcolor=\"{page}\" style=\"background:{page};\">
{frame}
</td></tr>
</table>
</body>
</html>",
        escape_html(&content.heading),
        content.scene.name(),
        escape_html(&content.preheader),
        "&nbsp;&zwnj;".repeat(60)
    )
}
