import { useEffect, useState } from 'react'
import './App.css'
import { apiFetch } from './api'

type JsonValue = any

function App() {
  const [memberMe, setMemberMe] = useState<JsonValue | null>(null)
  const [communityMe, setCommunityMe] = useState<JsonValue | null>(null)
  const [platformMe, setPlatformMe] = useState<JsonValue | null>(null)

  const [memberErr, setMemberErr] = useState<string | null>(null)
  const [communityErr, setCommunityErr] = useState<string | null>(null)
  const [platformErr, setPlatformErr] = useState<string | null>(null)

  // Member register/login
  const [memberEmail, setMemberEmail] = useState('')
  const [memberPassword, setMemberPassword] = useState('')
  const [memberDisplayName, setMemberDisplayName] = useState('')
  const [memberBio, setMemberBio] = useState('')

  // Community staff register/login
  const [communityEmail, setCommunityEmail] = useState('')
  const [communityPassword, setCommunityPassword] = useState('')
  const [communityTeamName, setCommunityTeamName] = useState('')
  const [communityTitle, setCommunityTitle] = useState('')

  // Platform staff register/login
  const [platformEmail, setPlatformEmail] = useState('')
  const [platformPassword, setPlatformPassword] = useState('')
  const [platformOrganization, setPlatformOrganization] = useState('')
  const [platformRole, setPlatformRole] = useState('')

  async function refreshAll() {
    await Promise.allSettled([refreshMember(), refreshCommunity(), refreshPlatform()])
  }

  async function refreshMember() {
    try {
      setMemberErr(null)
      const me = await apiFetch<JsonValue>('/api/member/me')
      setMemberMe(me)
    } catch (e: any) {
      setMemberMe(null)
      setMemberErr(String(e?.message || e))
    }
  }

  async function refreshCommunity() {
    try {
      setCommunityErr(null)
      const me = await apiFetch<JsonValue>('/api/community-staff/me')
      setCommunityMe(me)
    } catch (e: any) {
      setCommunityMe(null)
      setCommunityErr(String(e?.message || e))
    }
  }

  async function refreshPlatform() {
    try {
      setPlatformErr(null)
      const me = await apiFetch<JsonValue>('/api/platform-staff/me')
      setPlatformMe(me)
    } catch (e: any) {
      setPlatformMe(null)
      setPlatformErr(String(e?.message || e))
    }
  }

  useEffect(() => {
    void refreshAll()
  }, [])

  return (
    <div style={{ maxWidth: 980, margin: '0 auto', padding: 16 }}>
      <h1>Auth Demo (Rust + Axum + MySQL)</h1>
      <p>三类身份独立登录态：`member_sid` / `community_staff_sid` / `platform_staff_sid`（同设备可同时存在多个登录态）</p>
      <button onClick={() => void refreshAll()}>Refresh me</button>

      <hr />

      <section>
        <h2>Member</h2>
        <div style={{ display: 'flex', gap: 12, flexWrap: 'wrap' }}>
          <div style={{ minWidth: 220 }}>
            <label>Email</label>
            <input value={memberEmail} onChange={(e) => setMemberEmail(e.target.value)} />
          </div>
          <div style={{ minWidth: 220 }}>
            <label>Password</label>
            <input
              type="password"
              value={memberPassword}
              onChange={(e) => setMemberPassword(e.target.value)}
            />
          </div>
          <div style={{ minWidth: 220 }}>
            <label>Display Name</label>
            <input
              value={memberDisplayName}
              onChange={(e) => setMemberDisplayName(e.target.value)}
            />
          </div>
          <div style={{ minWidth: 220 }}>
            <label>Bio</label>
            <input value={memberBio} onChange={(e) => setMemberBio(e.target.value)} />
          </div>
        </div>
        <div style={{ marginTop: 8, display: 'flex', gap: 8, flexWrap: 'wrap' }}>
          <button
            onClick={async () => {
              await apiFetch('/api/member/register', {
                method: 'POST',
                body: JSON.stringify({
                  email: memberEmail,
                  password: memberPassword,
                  display_name: memberDisplayName,
                  bio: memberBio,
                }),
              })
              await refreshMember()
            }}
          >
            Register
          </button>
          <button
            onClick={async () => {
              await apiFetch('/api/member/login', {
                method: 'POST',
                body: JSON.stringify({
                  email: memberEmail,
                  password: memberPassword,
                }),
              })
              await refreshMember()
            }}
          >
            Login
          </button>
          <button
            onClick={async () => {
              await apiFetch('/api/member/logout', { method: 'POST' })
              await refreshMember()
            }}
          >
            Logout
          </button>
        </div>
        <pre style={{ background: '#111', color: '#0f0', padding: 12, overflow: 'auto' }}>
          {memberErr ? `Error: ${memberErr}` : memberMe ? JSON.stringify(memberMe, null, 2) : 'Not logged in'}
        </pre>
      </section>

      <hr />

      <section>
        <h2>Community Staff</h2>
        <div style={{ display: 'flex', gap: 12, flexWrap: 'wrap' }}>
          <div style={{ minWidth: 220 }}>
            <label>Email</label>
            <input value={communityEmail} onChange={(e) => setCommunityEmail(e.target.value)} />
          </div>
          <div style={{ minWidth: 220 }}>
            <label>Password</label>
            <input
              type="password"
              value={communityPassword}
              onChange={(e) => setCommunityPassword(e.target.value)}
            />
          </div>
          <div style={{ minWidth: 220 }}>
            <label>Team Name</label>
            <input
              value={communityTeamName}
              onChange={(e) => setCommunityTeamName(e.target.value)}
            />
          </div>
          <div style={{ minWidth: 220 }}>
            <label>Title</label>
            <input value={communityTitle} onChange={(e) => setCommunityTitle(e.target.value)} />
          </div>
        </div>
        <div style={{ marginTop: 8, display: 'flex', gap: 8, flexWrap: 'wrap' }}>
          <button
            onClick={async () => {
              await apiFetch('/api/community-staff/register', {
                method: 'POST',
                body: JSON.stringify({
                  email: communityEmail,
                  password: communityPassword,
                  team_name: communityTeamName,
                  title: communityTitle,
                }),
              })
              await refreshCommunity()
            }}
          >
            Register
          </button>
          <button
            onClick={async () => {
              await apiFetch('/api/community-staff/login', {
                method: 'POST',
                body: JSON.stringify({
                  email: communityEmail,
                  password: communityPassword,
                }),
              })
              await refreshCommunity()
            }}
          >
            Login
          </button>
          <button
            onClick={async () => {
              await apiFetch('/api/community-staff/logout', { method: 'POST' })
              await refreshCommunity()
            }}
          >
            Logout
          </button>
        </div>
        <pre style={{ background: '#111', color: '#0f0', padding: 12, overflow: 'auto' }}>
          {communityErr ? `Error: ${communityErr}` : communityMe ? JSON.stringify(communityMe, null, 2) : 'Not logged in'}
        </pre>
      </section>

      <hr />

      <section>
        <h2>Platform Staff</h2>
        <div style={{ display: 'flex', gap: 12, flexWrap: 'wrap' }}>
          <div style={{ minWidth: 220 }}>
            <label>Email</label>
            <input value={platformEmail} onChange={(e) => setPlatformEmail(e.target.value)} />
          </div>
          <div style={{ minWidth: 220 }}>
            <label>Password</label>
            <input
              type="password"
              value={platformPassword}
              onChange={(e) => setPlatformPassword(e.target.value)}
            />
          </div>
          <div style={{ minWidth: 220 }}>
            <label>Organization</label>
            <input
              value={platformOrganization}
              onChange={(e) => setPlatformOrganization(e.target.value)}
            />
          </div>
          <div style={{ minWidth: 220 }}>
            <label>Role</label>
            <input value={platformRole} onChange={(e) => setPlatformRole(e.target.value)} />
          </div>
        </div>
        <div style={{ marginTop: 8, display: 'flex', gap: 8, flexWrap: 'wrap' }}>
          <button
            onClick={async () => {
              await apiFetch('/api/platform-staff/register', {
                method: 'POST',
                body: JSON.stringify({
                  email: platformEmail,
                  password: platformPassword,
                  organization: platformOrganization,
                  role: platformRole,
                }),
              })
              await refreshPlatform()
            }}
          >
            Register
          </button>
          <button
            onClick={async () => {
              await apiFetch('/api/platform-staff/login', {
                method: 'POST',
                body: JSON.stringify({
                  email: platformEmail,
                  password: platformPassword,
                }),
              })
              await refreshPlatform()
            }}
          >
            Login
          </button>
          <button
            onClick={async () => {
              await apiFetch('/api/platform-staff/logout', { method: 'POST' })
              await refreshPlatform()
            }}
          >
            Logout
          </button>
        </div>
        <pre style={{ background: '#111', color: '#0f0', padding: 12, overflow: 'auto' }}>
          {platformErr ? `Error: ${platformErr}` : platformMe ? JSON.stringify(platformMe, null, 2) : 'Not logged in'}
        </pre>
      </section>
    </div>
  )
}

export default App
