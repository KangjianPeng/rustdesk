use super::ffi::{MediaCodecInfo, MediaCodecInfos};
use jni::{
    errors::Result,
    objects::{JIntArray, JObject, JObjectArray, JString, JValue},
    JNIEnv,
};

pub(super) fn detect(env: &mut JNIEnv, activity: &JObject) -> Result<Option<MediaCodecInfos>> {
    let sdk = env
        .get_static_field("android/os/Build$VERSION", "SDK_INT", "I")?
        .i()?;
    // API 28 cannot distinguish platform software codecs from hardware codecs reliably.
    if sdk < 29 {
        return Ok(None);
    }

    let resources = env
        .call_method(
            activity,
            "getResources",
            "()Landroid/content/res/Resources;",
            &[],
        )?
        .l()?;
    let metrics = env
        .call_method(
            &resources,
            "getDisplayMetrics",
            "()Landroid/util/DisplayMetrics;",
            &[],
        )?
        .l()?;
    let width = env.get_field(&metrics, "widthPixels", "I")?.i()?.max(0) as usize;
    let height = env.get_field(&metrics, "heightPixels", "I")?.i()?.max(0) as usize;

    let list = env.new_object("android/media/MediaCodecList", "(I)V", &[JValue::Int(0)])?;
    let infos = JObjectArray::from(
        env.call_method(
            &list,
            "getCodecInfos",
            "()[Landroid/media/MediaCodecInfo;",
            &[],
        )?
        .l()?,
    );
    let mut codecs = Vec::new();
    for index in 0..env.get_array_length(&infos)? {
        let result = env.with_local_frame(32, |env| read_codec(env, &infos, index));
        match result {
            Ok(found) => codecs.extend(found),
            Err(error) => {
                if env.exception_check()? {
                    env.exception_clear()?;
                }
                eprintln!("Unable to query Android MediaCodec entry {index}: {error}");
            }
        }
    }
    Ok(Some(MediaCodecInfos {
        version: sdk as usize,
        w: width,
        h: height,
        codecs,
    }))
}

fn read_codec(env: &mut JNIEnv, infos: &JObjectArray, index: i32) -> Result<Vec<MediaCodecInfo>> {
    let info = env.get_object_array_element(infos, index)?;
    if !env
        .call_method(&info, "isHardwareAccelerated", "()Z", &[])?
        .z()?
        || env.call_method(&info, "isSoftwareOnly", "()Z", &[])?.z()?
        || env.call_method(&info, "isAlias", "()Z", &[])?.z()?
    {
        return Ok(Vec::new());
    }
    let name = JString::from(
        env.call_method(&info, "getName", "()Ljava/lang/String;", &[])?
            .l()?,
    );
    let name: String = env.get_string(&name)?.into();
    let is_encoder = env.call_method(&info, "isEncoder", "()Z", &[])?.z()?;
    let types = JObjectArray::from(
        env.call_method(&info, "getSupportedTypes", "()[Ljava/lang/String;", &[])?
            .l()?,
    );
    let mut codecs = Vec::new();
    for index in 0..env.get_array_length(&types)? {
        let codec = env.with_local_frame(16, |env| -> Result<Option<MediaCodecInfo>> {
            let mime = JString::from(env.get_object_array_element(&types, index)?);
            let mime_type: String = env.get_string(&mime)?.into();
            if !matches!(mime_type.as_str(), "video/avc" | "video/hevc") {
                return Ok(None);
            }
            let caps = env
                .call_method(
                    &info,
                    "getCapabilitiesForType",
                    "(Ljava/lang/String;)Landroid/media/MediaCodecInfo$CodecCapabilities;",
                    &[JValue::Object(&mime)],
                )?
                .l()?;
            let formats = JIntArray::from(env.get_field(&caps, "colorFormats", "[I")?.l()?);
            let mut colors = vec![0; env.get_array_length(&formats)? as usize];
            env.get_int_array_region(&formats, 0, &mut colors)?;
            let nv12 = colors.contains(&21); // COLOR_FormatYUV420SemiPlanar
            if is_encoder && !nv12 {
                return Ok(None);
            }
            let video = env
                .call_method(
                    &caps,
                    "getVideoCapabilities",
                    "()Landroid/media/MediaCodecInfo$VideoCapabilities;",
                    &[],
                )?
                .l()?;
            let (min_width, max_width) = int_range(env, &video, "getSupportedWidths")?;
            let (min_height, max_height) = int_range(env, &video, "getSupportedHeights")?;
            let (min_bitrate, max_bitrate) = int_range(env, &video, "getBitrateRange")?;
            Ok(Some(MediaCodecInfo {
                name: name.clone(),
                is_encoder,
                hw: Some(true),
                mime_type,
                surface: colors.contains(&0x7f000789),
                nv12,
                low_latency: None,
                min_bitrate: min_bitrate / 1000,
                max_bitrate: max_bitrate / 1000,
                min_width: min_width as usize,
                max_width: max_width as usize,
                min_height: min_height as usize,
                max_height: max_height as usize,
            }))
        })?;
        codecs.extend(codec);
    }
    Ok(codecs)
}

fn int_range(env: &mut JNIEnv, caps: &JObject, getter: &str) -> Result<(u32, u32)> {
    let range = env
        .call_method(caps, getter, "()Landroid/util/Range;", &[])?
        .l()?;
    let lower = env
        .call_method(&range, "getLower", "()Ljava/lang/Comparable;", &[])?
        .l()?;
    let upper = env
        .call_method(&range, "getUpper", "()Ljava/lang/Comparable;", &[])?
        .l()?;
    Ok((
        env.call_method(lower, "intValue", "()I", &[])?.i()?.max(0) as u32,
        env.call_method(upper, "intValue", "()I", &[])?.i()?.max(0) as u32,
    ))
}
