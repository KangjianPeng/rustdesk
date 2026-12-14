#!/usr/bin/env bash
set -euo pipefail

project_dir=${1:?Expected the generated Dioxus Gradle project directory}
apk=${2:?Expected the output APK path}
repo_dir=$(cd "$(dirname "$0")/../.." && pwd)
resources="$project_dir/app/src/main/res"
activities="$project_dir/app/src/main/kotlin/dev/dioxus/main"

# Dioxus 0.7.10 generates a default v26 icon. API 28 is the app's minimum SDK.
install -D "$repo_dir/res/android/ic_launcher.xml" "$resources/mipmap-anydpi-v28/ic_launcher.xml"
install -D "$repo_dir/res/icon.png" "$resources/drawable-nodpi/rustdesk_launcher_logo.png"
install -D "$repo_dir/res/android/RustDeskActivity.kt" "$activities/RustDeskActivity.kt"
sed -i 's/^class MainActivity : WryActivity()$/class MainActivity : RustDeskActivity()/' "$activities/MainActivity.kt"
grep -qx 'class MainActivity : RustDeskActivity()' "$activities/MainActivity.kt"
(cd "$project_dir" && bash ./gradlew :app:assembleDebug)
cp "$project_dir/app/build/outputs/apk/debug/app-debug.apk" "$apk"
