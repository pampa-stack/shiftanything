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
