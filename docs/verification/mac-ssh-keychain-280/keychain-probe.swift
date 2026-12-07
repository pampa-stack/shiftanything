import Foundation
import Security

// Metadata only: never query, read or unlock a personal Keychain or any item.
guard CommandLine.arguments.count == 2 else { exit(64) }
let expected = CommandLine.arguments[1]
if let output = ProcessInfo.processInfo.environment["SHIFT280_PROBE_LOG"] {
    guard let home = ProcessInfo.processInfo.environment["HOME"],
          output == home + "/launch-probe.log" else { exit(64) }
    guard freopen(output, "w", stdout) != nil else { exit(74) }
}
SecKeychainSetUserInteractionAllowed(false)
func path(_ chain: SecKeychain) -> String? {
    var bytes = [CChar](repeating: 0, count: 4096)
    var length = UInt32(bytes.count)
    guard SecKeychainGetPath(chain, &length, &bytes) == errSecSuccess else { return nil }
    return String(cString: bytes)
}
var chain: SecKeychain?
guard SecKeychainCopyDefault(&chain) == errSecSuccess, let chain,
      path(chain) == expected else { print("FAIL default path differs"); exit(1) }
var status: SecKeychainStatus = 0
let statusResult = SecKeychainGetStatus(chain, &status)
guard statusResult == errSecSuccess, status & UInt32(kSecUnlockStateStatus) != 0 else { print("FAIL private Keychain locked: result=\(statusResult) flags=\(status)"); exit(1) }
var list: CFArray?
// The effective search list also includes the machine-wide system certificate
// Keychain. Never allow another user Keychain (in particular personal login).
let allowed = Set([expected, "/Library/Keychains/System.keychain"])
guard SecKeychainCopySearchList(&list) == errSecSuccess,
      let chains = list as? [SecKeychain], !chains.isEmpty,
      chains.contains(where: { path($0) == expected }),
      chains.allSatisfy({ allowed.contains(path($0) ?? "") }) else {
    print("FAIL effective search list contains an unexpected Keychain"); exit(1)
}
print("PASS Security.framework: private default; private/system search list; unlocked")
