pub struct Env;
impl Env {
    pub fn GetEnv() -> String {
        let url = if cfg!(feature = "sandbox") {
            "https://api.sandbox.midtrans.com"
        } else {
            "https://api.midtrans.com"
        };

        url.to_string()
    }
}
