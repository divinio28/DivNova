#!/usr/bin/env python3
"""DivNova runs its AI on the phone, or not at all (docs/LOCAL_AI.md).

Fails if the application or its engine could reach the network: a permission, a network library,
a network call, the address of a remote AI service. With merged manifests present (after a
build), reads them too, since a library can bring its own permissions.
`--self-test` checks that each rule really catches what it must.
"""
import pathlib
import re
import subprocess
import sys
import tempfile

PERMISSIONS = r"android\.permission\.(INTERNET|ACCESS_NETWORK_STATE|ACCESS_WIFI_STATE|CHANGE_NETWORK_STATE|BLUETOOTH\w*|NEARBY_WIFI_DEVICES)"
LIBRARIES = r"okhttp|retrofit|ktor|volley|firebase|play-services|com\.google\.ai|generativeai|openai|anthropic|langchain|apollo|grpc|sentry|crashlytics|aicore|mlkit"
CRATES = r'^(reqwest|hyper|ureq|isahc|curl|curl-sys|tokio|async-std|socket2|mio|openssl|openssl-sys|native-tls|rustls|tungstenite|tonic|quinn|hf-hub|async-openai) v'
CALLS = r"java\.net\.(URL|HttpURLConnection|Socket|ServerSocket|DatagramSocket|http)|javax\.net|android\.webkit|android\.net\.(ConnectivityManager|Network\b|http)|DownloadManager|std::net|TcpStream|UdpSocket"
SERVICES = r"api\.openai\.com|api\.anthropic\.com|generativelanguage\.googleapis|aiplatform\.googleapis|api-inference\.huggingface|api\.mistral\.ai|api\.groq\.com|openrouter\.ai|api\.cohere|api\.deepseek\.com|bedrock-runtime"


TARGETS = ("aarch64-linux-android", "armv7-linux-androideabi", "x86_64-linux-android")


def shipped(root):
    """Every Rust package built into the library of the phone. Cargo.lock also lists other systems."""
    return "".join(
        subprocess.run(
            ["cargo", "tree", "--locked", "-p", "android-bridge", "-e", "normal", "--prefix", "none", "--target", target],
            cwd=root / "rust", check=True, capture_output=True, text=True,
        ).stdout
        for target in TARGETS
    )


def crates(tree):
    return sorted({f"shipped Rust package: {hit.group(1)}" for hit in re.finditer(CRATES, tree, re.M)})


def failures(root):
    found = []

    def look(path, *rules):
        # A comment may name what is forbidden.
        text = re.sub(r"<!--.*?-->|/\*.*?\*/|(?<!:)//[^\n]*", "", path.read_text(errors="replace"), flags=re.S)
        for rule in rules:
            for hit in re.finditer(rule, text, re.I):
                found.append(f"{path.relative_to(root)}: {hit.group(0)}")

    for path in sorted(root.glob("android/**/*")):
        if not path.is_file():
            continue
        built = "build" in path.relative_to(root).parts
        if path.name == "AndroidManifest.xml" and (not built or "merged_manifest" in str(path)) and "AndroidTest" not in str(path):
            look(path, PERMISSIONS)
        elif not built and path.suffix in (".kts", ".toml", ".gradle"):
            look(path, LIBRARIES)
        elif not built and path.suffix in (".kt", ".java") and "/androidTest/" not in str(path) and "/test/" not in str(path):
            look(path, CALLS, SERVICES)
    for path in sorted(root.glob("rust/*/src/**/*.rs")):
        look(path, CALLS, SERVICES)
    return found


def self_test():
    good = {
        "android/app/src/main/AndroidManifest.xml": "<!-- no android.permission.INTERNET --><manifest/>",
        "android/app/build.gradle.kts": 'implementation("androidx.room:room")',
        "android/app/src/main/A.kt": 'val s = "https://developer.android.com" // java.net.URL is forbidden',
        "rust/engine/src/lib.rs": "// std::net is forbidden\nfn a() {}",
    }
    bad = {
        "android/app/src/main/AndroidManifest.xml": '<uses-permission android:name="android.permission.INTERNET"/>',
        "android/app/build/intermediates/merged_manifest/debug/AndroidManifest.xml": '<uses-permission android:name="android.permission.INTERNET"/>',
        "android/app/build.gradle.kts": 'implementation("com.squareup.okhttp3:okhttp:5")',
        "android/app/src/main/A.kt": "import java.net.HttpURLConnection",
        "android/app/src/main/B.kt": 'val s = "https://api.openai.com/v1"',
        "rust/engine/src/lib.rs": "use std::net::TcpStream;",
    }
    for name, text in [(None, None), *bad.items()]:
        with tempfile.TemporaryDirectory() as folder:
            root = pathlib.Path(folder)
            for path, content in {**good, **({name: text} if name else {})}.items():
                (root / path).parent.mkdir(parents=True, exist_ok=True)
                (root / path).write_text(content)
            assert bool(failures(root)) == bool(name), name or "the clean project is refused"
    assert crates("flate2 v1.0\nreqwest v0.12.0\n") == ["shipped Rust package: reqwest"]
    print(f"self-test: {len(bad) + 1} violations caught, clean project accepted")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
    here = pathlib.Path(__file__).resolve().parent.parent
    problems = failures(here) + crates(shipped(here))
    print("\n".join(problems) or "local only: no network permission, library, call or remote AI service")
    sys.exit(bool(problems))
