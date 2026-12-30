# JNA and the UniFFI bindings are reached by name from native code.
-keep class com.sun.jna.** { *; }
-keep class org.divnova.core.engine.ffi.** { *; }
-dontwarn java.awt.**
