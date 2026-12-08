"""Closed metadata-only noise policy authorized by MAIN on 8 December 2026."""
SYSTEM_DOMAINS = frozenset({
    'ContextStoreAgent', 'TokenBucketRateLimiter', 'diagnostics_agent',
    'familycircled', 'knowledge-agent', 'pbs', 'siriknowledged',
    'mbuseragent', 'sharedfilelistd', 'loginwindow',
})


def system_preference_name(name):
    if not name.endswith('.plist'):
        return False
    domain = name.removesuffix('.plist')
    return (domain in SYSTEM_DOMAINS or domain.startswith('com.apple.')
            or domain.startswith('systemgroup.com.apple.'))


def system_shared_file_list(path, login_home):
    """Exact macOS recent-items directory; never a similarly named or linked entry."""
    recent = login_home / 'Library/Application Support/com.apple.sharedfilelist'
    if recent.is_symlink() or not recent.is_dir() or path.is_symlink():
        return False
    if path == recent:
        return True
    return (path.is_relative_to(recent) and path.is_file()
            and path.resolve().is_relative_to(recent.resolve()))
