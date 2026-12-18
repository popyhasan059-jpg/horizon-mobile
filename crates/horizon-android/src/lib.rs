use jni::objects::{JClass, JString};
use jni::sys::jstring;
use jni::JNIEnv;

#[no_mangle]
pub extern "system" fn Java_com_horizon_mobile_MainActivity_nativeEngineStatus(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let message = env
        .new_string("Horizon Rust Engine Connected!")
        .expect("Could not create Java string");

    message.into_raw()
}