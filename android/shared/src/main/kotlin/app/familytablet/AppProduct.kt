package app.familytablet

import app.familytablet.shared.BuildConfig

/** How both apps name themselves to the server, in each request: see `app_version.rs`. */
const val APP_PRODUCT = "FamilyTablet/${BuildConfig.APP_VERSION}"
