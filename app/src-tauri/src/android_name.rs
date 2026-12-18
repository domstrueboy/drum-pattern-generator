//! A picked file's name as Android lists it. A content link from the
//! picker's search or recent files carries only an id, so the name is
//! asked of the content resolver, as the picker itself shows it.

use jni::objects::{JObject, JString, JValue};
use jni::{JNIEnv, JavaVM};

/// The name `uri` is listed under, if Android knows one.
pub(crate) fn display_name(uri: &str) -> Option<String> {
    let ctx = ndk_context::android_context();
    // SAFETY: the VM and the activity are the app's own, alive while it runs.
    let vm = unsafe { JavaVM::from_raw(ctx.vm().cast()) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;
    // SAFETY: the activity's context, a global reference the app holds.
    let context = unsafe { JObject::from_raw(ctx.context().cast()) };
    let name = query(&mut env, &context, uri);
    if name.is_err() {
        // A Java exception - a link we may not query - is ours to clear.
        let _ = env.exception_clear();
    }
    name.ok().flatten().filter(|n| !n.is_empty())
}

fn query(env: &mut JNIEnv, context: &JObject, uri: &str) -> jni::errors::Result<Option<String>> {
    let resolver = env
        .call_method(
            context,
            "getContentResolver",
            "()Landroid/content/ContentResolver;",
            &[],
        )?
        .l()?;
    let text = env.new_string(uri)?;
    let uri = env
        .call_static_method(
            "android/net/Uri",
            "parse",
            "(Ljava/lang/String;)Landroid/net/Uri;",
            &[JValue::Object(&text)],
        )?
        .l()?;
    // OpenableColumns.DISPLAY_NAME.
    let column = env.new_string("_display_name")?;
    let projection = env.new_object_array(1, "java/lang/String", &column)?;
    let null = JObject::null();
    let cursor = env
        .call_method(
            &resolver,
            "query",
            "(Landroid/net/Uri;[Ljava/lang/String;Ljava/lang/String;[Ljava/lang/String;Ljava/lang/String;)Landroid/database/Cursor;",
            &[
                JValue::Object(&uri),
                JValue::Object(&projection),
                JValue::Object(&null),
                JValue::Object(&null),
                JValue::Object(&null),
            ],
        )?
        .l()?;
    if cursor.is_null() {
        return Ok(None);
    }
    // Closed whatever the read gave: a cursor left open is a leak Android
    // reports.
    let name = first_string(env, &cursor);
    if name.is_err() {
        let _ = env.exception_clear();
    }
    env.call_method(&cursor, "close", "()V", &[])?;
    name
}

/// The cursor's first row's first column, if it has one.
fn first_string(env: &mut JNIEnv, cursor: &JObject) -> jni::errors::Result<Option<String>> {
    if !env.call_method(cursor, "moveToFirst", "()Z", &[])?.z()? {
        return Ok(None);
    }
    let value = env
        .call_method(
            cursor,
            "getString",
            "(I)Ljava/lang/String;",
            &[JValue::Int(0)],
        )?
        .l()?;
    if value.is_null() {
        return Ok(None);
    }
    Ok(Some(env.get_string(&JString::from(value))?.into()))
}
