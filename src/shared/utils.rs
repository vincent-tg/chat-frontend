// Utility functions

// Generate a UUID using the browser's crypto API
pub fn generate_uuid() -> String {
    let window = web_sys::window().expect("no global `window` exists");
    let crypto = window.crypto().expect("crypto should be available");
    
    // Try to use crypto.randomUUID() if available (modern browsers)
    let uuid_js = js_sys::Reflect::get(&crypto, &wasm_bindgen::JsValue::from_str("randomUUID"))
        .ok()
        .and_then(|v| {
            if v.is_function() {
                Some(v.into())
            } else {
                None
            }
        })
        .and_then(|f: js_sys::Function| {
            f.call0(&crypto).ok().and_then(|v| v.as_string())
        });
    
    if let Some(uuid_str) = uuid_js {
        return uuid_str;
    }
    
    // Fallback: generate a UUID v4-like string using crypto.getRandomValues
    let mut buffer = [0u8; 16];
    crypto.get_random_values_with_u8_array(&mut buffer).ok();
    let mut values: Vec<u8> = buffer.to_vec();
    
    // Set version (4) and variant bits for UUID v4
    values[6] = (values[6] & 0x0f) | 0x40; // Version 4
    values[8] = (values[8] & 0x3f) | 0x80; // Variant bits: 10xx
    
    // Format as UUID v4: xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx
    let chars = "0123456789abcdef";
    let mut id = String::with_capacity(36);
    
    for (i, &byte) in values.iter().enumerate() {
        if i == 4 || i == 6 || i == 8 || i == 10 {
            id.push('-');
        }
        id.push(chars.chars().nth((byte >> 4) as usize).unwrap());
        id.push(chars.chars().nth((byte & 0xf) as usize).unwrap());
    }
    
    id
}

