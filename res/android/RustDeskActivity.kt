package dev.dioxus.main

import android.webkit.WebView
import androidx.activity.OnBackPressedCallback

open class RustDeskActivity : WryActivity() {
    override fun onWebViewCreate(webView: WebView) {
        super.onWebViewCreate(webView)
        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                webView.evaluateJavascript(
                    """(() => {
                        const dialogs = document.querySelectorAll('dialog.android-modal[open]');
                        const dialog = dialogs[dialogs.length - 1];
                        if (dialog) {
                            dialog.dispatchEvent(new Event('cancel', { cancelable: true }));
                            return true;
                        }
                        const page = document.querySelector(
                            '.android-settings-detail, .android-remote, .android-nav-item[aria-current="page"]:not(:first-child)'
                        );
                        if (!page) return false;
                        page.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
                        return true;
                    })()""".trimIndent()
                ) { handled ->
                    if (handled != "true") {
                        isEnabled = false
                        try {
                            onBackPressedDispatcher.onBackPressed()
                        } finally {
                            isEnabled = true
                        }
                    }
                }
            }
        })
    }
}
