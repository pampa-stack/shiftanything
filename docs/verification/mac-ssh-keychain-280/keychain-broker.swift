import Foundation
import Security
import Darwin

// Own test Keychain only. The password arrives through an owner-only Unix socket,
// never through argv, environment, disk contents or a system dialog.
guard CommandLine.arguments.count == 2,
      let home = ProcessInfo.processInfo.environment["HOME"] else { exit(64) }
let endpoint = CommandLine.arguments[1]
let expected = home + "/Library/Keychains/shift-test.keychain-db"
guard endpoint == home + "/k.sock" else { exit(64) }
SecKeychainSetUserInteractionAllowed(false)
let fd = socket(AF_UNIX, SOCK_STREAM, 0)
guard fd >= 0 else { exit(71) }
defer { close(fd) }
var address = sockaddr_un()
address.sun_family = sa_family_t(AF_UNIX)
let bytes = Array(endpoint.utf8CString)
guard bytes.count <= MemoryLayout.size(ofValue: address.sun_path) else { exit(64) }
withUnsafeMutableBytes(of: &address.sun_path) { target in
    for (offset, byte) in bytes.enumerated() { target[offset] = UInt8(bitPattern: byte) }
}
let connected = withUnsafePointer(to: &address) { pointer in
    pointer.withMemoryRebound(to: sockaddr.self, capacity: 1) {
        Darwin.connect(fd, $0, socklen_t(MemoryLayout<sockaddr_un>.size))
    }
}
guard connected == 0 else { exit(71) }
var password = [UInt8](repeating: 0, count: 64)
var received = 0
while received < password.count {
    let remaining = password.count - received
    let count = password.withUnsafeMutableBytes {
        Darwin.read(fd, $0.baseAddress!.advanced(by: received), remaining)
    }
    guard count > 0 else { exit(74) }
    received += count
}
var chain: SecKeychain?
let opened = SecKeychainOpen(expected, &chain)
let unlocked: OSStatus
if opened == errSecSuccess, let chain {
    unlocked = password.withUnsafeBytes { SecKeychainUnlock(chain, UInt32($0.count), $0.baseAddress, true) }
} else { unlocked = opened }
_ = password.withUnsafeMutableBytes { $0.initializeMemory(as: UInt8.self, repeating: 0) }
let message = unlocked == errSecSuccess ? "PASS GUI private Keychain unlocked\n" : "FAIL GUI private Keychain unlock OSStatus=\(unlocked)\n"
_ = message.withCString { Darwin.write(fd, $0, strlen($0)) }
guard unlocked == errSecSuccess else { exit(1) }
// Retain the reference for the entire child proof; SSH and GUI are different
// security sessions. EOF means the controller finished or failed.
var control: UInt8 = 0
_ = Darwin.read(fd, &control, 1)
withExtendedLifetime(chain) {}
