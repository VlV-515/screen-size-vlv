// swift-tools-version: 5.9

import PackageDescription

let package = Package(
    name: "screen-size-vlv",
    platforms: [
        .macOS(.v13)
    ],
    products: [
        .executable(name: "screen-size-vlv", targets: ["ScreenSizeVLv"])
    ],
    targets: [
        .executableTarget(
            name: "ScreenSizeVLv",
            path: "Sources/ScreenSizeVLv",
            linkerSettings: [
                .linkedFramework("ApplicationServices"),
                .linkedFramework("Carbon"),
                .linkedFramework("ServiceManagement")
            ]
        )
    ]
)
