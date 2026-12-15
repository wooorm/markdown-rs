#![cfg(feature = "std")]

use markdown::{message::Message, to_html_with_options, Options, ParseOptions};
use std::error::Error;

fn compile_mdx(input: &str) -> Result<String, Box<dyn Error>> {
    let options = Options {
        parse: ParseOptions::mdx(),
        ..Default::default()
    };
    Ok(to_html_with_options(input, &options)?)
}

#[test]
fn mdx_error_can_be_boxed() {
    let error = compile_mdx("{a").unwrap_err();

    assert!(error.downcast_ref::<Message>().is_some());
    assert!(error
        .to_string()
        .contains("Unexpected end of file in expression"));
}
