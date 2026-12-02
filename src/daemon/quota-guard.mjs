// RetrieveUserQuotaSummary({ forceRefresh: true }) 不可绕过全局冷却守卫（防宿主风控）
// 无论前端面板或外部 RPC 如何频发 forceRefresh: true，按窗口/Scope 严格强制 >= 60s 冷却窗口：
// 冷却期内优先直接复用该 Scope 最近缓存结果；若无可用缓存，则降级为非强制刷新 {}。

export const MIN_QUOTA_FORCE_REFRESH_COOLDOWN_MS = 60_000;

function normalizeGuardScope(scopeKey) {
  const s = typeof scopeKey === 'string' ? scopeKey.trim() : '';
  return s || 'default';
}

export class QuotaForceRefreshGuard {
  constructor({ cooldownMs = MIN_QUOTA_FORCE_REFRESH_COOLDOWN_MS, now = Date.now } = {}) {
    const parsed = Number(cooldownMs);
    this.cooldownMs =
      Number.isFinite(parsed) && parsed >= MIN_QUOTA_FORCE_REFRESH_COOLDOWN_MS
        ? parsed
        : MIN_QUOTA_FORCE_REFRESH_COOLDOWN_MS;
    this.now = typeof now === 'function' ? now : Date.now;
    this._buckets = new Map();
    this._buckets.set('default', {
      lastForceRefreshAt: -Infinity,
      cachedResult: null,
      cachedAt: -Infinity,
    });
  }

  _getBucket(scopeKey = 'default') {
    const key = normalizeGuardScope(scopeKey);
    let bucket = this._buckets.get(key);
    if (!bucket) {
      if (this._buckets.size >= 64) {
        const oldestKey = this._buckets.keys().next().value;
        if (oldestKey && oldestKey !== 'default') this._buckets.delete(oldestKey);
      }
      bucket = {
        lastForceRefreshAt: -Infinity,
        cachedResult: null,
        cachedAt: -Infinity,
      };
      this._buckets.set(key, bucket);
    }
    return bucket;
  }

  get _lastForceRefreshAt() {
    return this._getBucket('default').lastForceRefreshAt;
  }
  set _lastForceRefreshAt(v) {
    this._getBucket('default').lastForceRefreshAt = v;
  }
  get _cachedResult() {
    return this._getBucket('default').cachedResult;
  }
  set _cachedResult(v) {
    this._getBucket('default').cachedResult = v;
  }
  get _cachedAt() {
    return this._getBucket('default').cachedAt;
  }
  set _cachedAt(v) {
    this._getBucket('default').cachedAt = v;
  }

  /**
   * 按窗口/Scope 评估一次 RetrieveUserQuotaSummary 请求：
   * - 非 forceRefresh 请求直接放行（并在成功后记录到对应 Scope 缓存）；
   * - forceRefresh: true 请求检查该 Scope 60s 冷却：
   *   - 冷却外：放行 forceRefresh: true，并锁定新一轮 60s 冷却计时；
   *   - 冷却内且该 Scope 存在有效缓存：直接短路返回 cached（0 宿主 RPC，绝不跨窗口串台）；
   *   - 冷却内且无有效缓存：降级为 { forceRefresh: false }（剥离 forceRefresh）。
   */
  prepare(body = {}, scopeKey = 'default') {
    const wantsForce = Boolean(body && typeof body === 'object' && body.forceRefresh === true);
    if (!wantsForce) {
      return {
        action: 'forward',
        body: body && typeof body === 'object' ? { ...body, forceRefresh: false } : {},
        downgraded: false,
      };
    }

    const bucket = this._getBucket(scopeKey);
    const nowMs = this.now();
    const elapsedSinceForce = nowMs - bucket.lastForceRefreshAt;
    if (elapsedSinceForce < this.cooldownMs) {
      const hasFreshCache =
        bucket.cachedResult !== null && nowMs - bucket.cachedAt < this.cooldownMs;
      if (hasFreshCache) {
        return {
          action: 'cached',
          result: bucket.cachedResult,
          remainingMs: Math.max(0, this.cooldownMs - elapsedSinceForce),
          downgraded: true,
        };
      }
      const nextBody = { ...(body && typeof body === 'object' ? body : {}) };
      delete nextBody.forceRefresh;
      return {
        action: 'forward',
        body: nextBody,
        remainingMs: Math.max(0, this.cooldownMs - elapsedSinceForce),
        downgraded: true,
      };
    }

    bucket.lastForceRefreshAt = nowMs;
    return {
      action: 'forward',
      body: { ...(body && typeof body === 'object' ? body : {}), forceRefresh: true },
      downgraded: false,
    };
  }

  recordSuccess(result, scopeKey = 'default') {
    if (result && typeof result === 'object') {
      const bucket = this._getBucket(scopeKey);
      bucket.cachedResult = result;
      bucket.cachedAt = this.now();
    }
  }

  getState(scopeKey = 'default') {
    const bucket = this._getBucket(scopeKey);
    const nowMs = this.now();
    const remainingMs = Math.max(0, this.cooldownMs - (nowMs - bucket.lastForceRefreshAt));
    return {
      scopeKey: normalizeGuardScope(scopeKey),
      cooldownMs: this.cooldownMs,
      lastForceRefreshAt: Number.isFinite(bucket.lastForceRefreshAt) ? bucket.lastForceRefreshAt : 0,
      hasCache: bucket.cachedResult !== null,
      remainingMs,
    };
  }
}
