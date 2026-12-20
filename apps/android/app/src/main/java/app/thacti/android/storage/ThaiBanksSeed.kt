package app.thacti.android.storage

object ThaiBanksSeed {
    /**
     * 18 major Thai banking & e-Wallet apps + 6 password managers / 2FA authenticators.
     * Solves Acti Android v3.1.0.6's 0-Thai-bank gap in `lb1.java`.
     */
    val BUILTIN_BLOCKED_PACKAGES: List<Pair<String, String>> = listOf(
        // Thai Banks & e-Wallets (18)
        "com.kasikorn.retail.mbanking.wap" to "K PLUS",
        "com.kasikornbank.kplus.sme" to "K PLUS SME",
        "com.kasikornbank.make" to "MAKE by KBank",
        "com.kasikornbank.kline" to "LINE BK",
        "com.scb.phone" to "SCB EASY",
        "com.ktb.biz.next" to "Krungthai NEXT",
        "ktbcs.netbank" to "Krungthai NEXT (Legacy)",
        "com.krungthai.paotang" to "เป๋าตัง (Paotang)",
        "com.krungsri.kma" to "KMA (Krungsri)",
        "com.krungsri.kept" to "Kept by Krungsri",
        "com.bbl.mobilebanking" to "Bangkok Bank Mobile",
        "com.ttbbank.oneapp" to "ttb touch",
        "com.gsb.mymo" to "MyMo by GSB",
        "com.baac.baacmobile" to "BAAC Mobile",
        "th.co.truemoney.wallet" to "TrueMoney",
        "com.shopeepay.th" to "ShopeePay TH",
        "com.uob.mightyth" to "UOB TMRW TH",
        "com.cimbthai.digital" to "CIMB Thai",
        // Password Managers & 2FA (6)
        "com.onepassword.android" to "1Password",
        "com.x8bit.bitwarden" to "Bitwarden",
        "com.kunzisoft.keepass.free" to "KeePassDX",
        "com.google.android.apps.authenticator2" to "Google Authenticator",
        "com.azure.authenticator" to "Microsoft Authenticator",
        "com.authy.authy" to "Authy",
    )

    val SENSITIVE_FIELD_KEYWORDS: List<String> = listOf(
        // Thai sensitive hints
        "รหัสผ่าน",
        "รหัสผ่านครั้งเดียว",
        "เลขบัตร",
        "บัตรเครดิต",
        "บัตรเดบิต",
        "รหัสหลังบัตร",
        "เลขบัญชี",
        "รหัสพิน",
        "เลขประจำตัวประชาชน",
        // English sensitive hints
        "password",
        "passcode",
        "pin",
        "otp",
        "cvv",
        "cvc",
        "card number",
        "credit card",
        "verification code",
        "security code",
    )
}
