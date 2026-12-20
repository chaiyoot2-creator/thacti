# Keep kotlinx.serialization serializers
-keepattributes *Annotation*, InnerClasses
-dontnote kotlinx.serialization.AnnotationsKt
-keepclassmembers class kotlinx.serialization.json.** {
    *** Companion;
}
-keepclasseswithmembers class kotlinx.serialization.json.** {
    kotlinx.serialization.KSerializer serializer(...);
}
-keep,includedescriptorclasses class app.thacti.android.**$$serializer { *; }
-keepclassmembers class app.thacti.android.** {
    *** Companion;
}
-keepclasseswithmembers class app.thacti.android.** {
    kotlinx.serialization.KSerializer serializer(...);
}

# OkHttp optional deps not bundled on Android
-dontwarn okhttp3.**
-dontwarn okio.**
-dontwarn org.conscrypt.**
-dontwarn org.bouncycastle.**
-dontwarn org.openjsse.**
