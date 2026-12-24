use super::*;

const RECEIPT: LoginReceipt = LoginReceipt([7; 32]);

#[test]
fn an_app_takes_only_its_own_logins_receipt() {
    let hex = RECEIPT.to_hex();
    let found = |address: &str| receipt_in_app_address(address, "one");
    let good = format!("hallofworlds://login?state=one&receipt={hex}");
    assert_eq!(found(&good), Some(RECEIPT));
    assert_eq!(found(&format!("{good}#_=_")), Some(RECEIPT));
    for bad in [
        String::new(),
        "hallofworlds://login".into(),
        "hallofworlds://login?state=one".into(),
        "hallofworlds://login?state=one&receipt=abc".into(),
        format!("hallofworlds://login?receipt={hex}"),
        format!("hallofworlds://login?state=two&receipt={hex}"),
        format!("hallofworlds://other?state=one&receipt={hex}"),
        format!("https://login?state=one&receipt={hex}"),
    ] {
        assert_eq!(found(&bad), None, "{bad}");
    }
}
