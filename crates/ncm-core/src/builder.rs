use std::borrow::Cow;
use std::future::Future;
use std::str::FromStr;

use http::{HeaderMap, HeaderName, HeaderValue};

use crate::client::{ApiResponse, ClientHandle};
use crate::envelope::{Envelope, EnvelopeRef};
use crate::error::Error;
use crate::session::Session;
use crate::session_store::SessionStore;
use crate::types::{
    AntiCheat, CallSpec, CheckTokenPolicy, DecodeKind, EnvelopeId, Platform, RequestHost,
    RequestParams,
};

/// Base trait implemented by every completed generated builder.
///
/// Required parameters are enforced by the builder's type state; optional
/// setters are inherent methods. The per-endpoint facts that the pipeline needs
/// are associated constants, so `prepare()` assembles a [`CallSpec`] straight
/// from `const`s without copying an "API metadata" struct.
pub trait RequestBuilder: Sized {
    type Params: RequestParams + 'static;
    type Response: serde::de::DeserializeOwned + Send + 'static;

    /// Stable identifier used in errors and logs.
    const LABEL: &'static str;
    /// Logical NCM path, always `/api/...`.
    const PATH: &'static str;
    const METHOD: http::Method;
    /// Default envelope; a call-site override replaces it.
    const ENVELOPE: EnvelopeId;
    /// Source platform; selects the runtime fingerprint.
    const PLATFORM: Platform;
    const HOST: RequestHost = RequestHost::Envelope;
    const DECODE: DecodeKind;
    const ANTI_CHEAT: AntiCheat;
    const IDEMPOTENT: bool;

    fn params(&self) -> &Self::Params;
    fn params_mut(&mut self) -> &mut Self::Params;
    fn envelope_override(&mut self) -> &mut Option<EnvelopeRef>;
    fn envelope_ref(&self) -> &Option<EnvelopeRef>;
    fn extra_headers(&mut self) -> &mut HeaderMap;
    fn extra_headers_ref(&self) -> &HeaderMap;
    fn client(&self) -> &ClientHandle;

    /// Check required parameters before a request is sealed.
    fn validate(&self) -> Result<(), Error> {
        Ok(())
    }

    /// Adjust a typed response using the parameters of this request.
    fn postprocess_response(_params: &Self::Params, _response: &mut ApiResponse<Self::Response>) {}

    fn label(&self) -> &'static str {
        Self::LABEL
    }

    fn platform(&self) -> Platform {
        Self::PLATFORM
    }

    fn decode(&self) -> DecodeKind {
        Self::DECODE
    }

    fn anti_cheat(&self) -> AntiCheat {
        Self::ANTI_CHEAT
    }

    /// Apply endpoint-specific request overrides after lowering the builder.
    fn apply_spec_overrides(&self, _spec: &mut CallSpec) -> Result<(), Error> {
        Ok(())
    }

    /// Override the envelope for this one call.
    fn envelope(mut self, id: EnvelopeId) -> Self {
        *self.envelope_override() = Some(EnvelopeRef::Id(id));
        self
    }

    /// Override with a caller-provided envelope implementation.
    fn envelope_with(mut self, envelope: std::sync::Arc<dyn Envelope>) -> Self {
        *self.envelope_override() = Some(EnvelopeRef::Custom(envelope));
        self
    }

    /// Attach an extra request header (anti-cheat token, X-Real-IP, ...).
    fn header_str(mut self, name: &str, value: &str) -> Self {
        if let (Ok(name), Ok(value)) = (HeaderName::from_str(name), HeaderValue::from_str(value)) {
            self.extra_headers().insert(name, value);
        }
        self
    }

    /// Choose the check-token policy for this call. Defaults to `Auto`.
    fn anticheat(self, policy: CheckTokenPolicy) -> CheckTokenBuilder<Self> {
        CheckTokenBuilder {
            inner: self,
            policy,
        }
    }

    /// Lower to the transport-independent call description. Pure: no I/O and no
    /// session mutation.
    fn prepare(&self) -> Result<CallSpec, Error> {
        self.validate()?;
        let mut spec = CallSpec {
            label: Cow::Borrowed(Self::LABEL),
            path: Cow::Borrowed(Self::PATH),
            method: Self::METHOD.clone(),
            envelope: Some(
                self.envelope_ref()
                    .clone()
                    .unwrap_or(EnvelopeRef::Id(Self::ENVELOPE)),
            ),
            platform: Some(self.platform()),
            host: Self::HOST,
            params: self.params().encode()?,
            cookie_overrides: Default::default(),
            strip_app_cookies: false,
            headers: self.extra_headers_ref().clone(),
            decode: Self::DECODE,
            anti_cheat: Self::ANTI_CHEAT,
            check_token_policy: None,
            idempotent: Self::IDEMPOTENT,
        };
        self.apply_spec_overrides(&mut spec)?;
        Ok(spec)
    }

    /// Send against a shared session store; concurrent calls may overlap.
    fn execute_raw_store<'a>(
        self,
        store: &'a SessionStore,
    ) -> impl Future<Output = Result<crate::client::DecodedResponse, Error>> + Send + 'a
    where
        Self: Send + 'a,
    {
        let client = self.client().clone();
        async move {
            let spec = self.prepare()?;
            client.send_store(store, spec).await
        }
    }

    /// Send and return the decoded envelope body without interpreting it.
    fn execute_raw<'a>(
        self,
        session: &'a mut Session,
    ) -> impl Future<Output = Result<crate::client::DecodedResponse, Error>> + Send + 'a
    where
        Self: Send + 'a,
    {
        let client = self.client().clone();
        async move {
            let spec = self.prepare()?;
            client.send(session, spec).await
        }
    }

    /// For `DecodeKind::Redirect` endpoints: return the 302 `Location`.
    fn execute_location<'a>(
        self,
        session: &'a mut Session,
    ) -> impl Future<Output = Result<String, Error>> + Send + 'a
    where
        Self: Send + 'a,
    {
        let client = self.client().clone();
        async move {
            let spec = self.prepare()?;
            let decoded = client.send(session, spec).await?;
            decoded
                .location
                .ok_or_else(|| Error::Decode("expected a 302 Location header".into()))
        }
    }

    /// Seal, send, decode against a shared session store.
    fn execute_store<'a>(
        self,
        store: &'a SessionStore,
    ) -> impl Future<Output = Result<ApiResponse<Self::Response>, Error>> + Send + 'a
    where
        Self: Send + 'a,
    {
        let client = self.client().clone();
        async move {
            let spec = self.prepare()?;
            let mut response = client.execute_store(store, spec).await?;
            Self::postprocess_response(self.params(), &mut response);
            Ok(response)
        }
    }

    /// Seal, send, decode against an explicit session.
    fn execute<'a>(
        self,
        session: &'a mut Session,
    ) -> impl Future<Output = Result<ApiResponse<Self::Response>, Error>> + Send + 'a
    where
        Self: Send + 'a,
    {
        let client = self.client().clone();
        async move {
            let spec = self.prepare()?;
            let mut response = client.execute(session, spec).await?;
            Self::postprocess_response(self.params(), &mut response);
            Ok(response)
        }
    }
}

/// A completed builder with a per-call check-token policy attached.
///
/// Endpoint-specific setters must be called before this wrapper; `RequestBuilder`
/// methods such as `envelope`, `header_str`, and `execute` remain available.
pub struct CheckTokenBuilder<B> {
    inner: B,
    policy: CheckTokenPolicy,
}

impl<B: RequestBuilder> RequestBuilder for CheckTokenBuilder<B> {
    type Params = B::Params;
    type Response = B::Response;

    const LABEL: &'static str = B::LABEL;
    const PATH: &'static str = B::PATH;
    const METHOD: http::Method = B::METHOD;
    const ENVELOPE: EnvelopeId = B::ENVELOPE;
    const PLATFORM: Platform = B::PLATFORM;
    const HOST: RequestHost = B::HOST;
    const DECODE: DecodeKind = B::DECODE;
    const ANTI_CHEAT: AntiCheat = B::ANTI_CHEAT;
    const IDEMPOTENT: bool = B::IDEMPOTENT;

    fn params(&self) -> &Self::Params {
        self.inner.params()
    }

    fn params_mut(&mut self) -> &mut Self::Params {
        self.inner.params_mut()
    }

    fn envelope_override(&mut self) -> &mut Option<EnvelopeRef> {
        self.inner.envelope_override()
    }

    fn envelope_ref(&self) -> &Option<EnvelopeRef> {
        self.inner.envelope_ref()
    }

    fn extra_headers(&mut self) -> &mut HeaderMap {
        self.inner.extra_headers()
    }

    fn extra_headers_ref(&self) -> &HeaderMap {
        self.inner.extra_headers_ref()
    }

    fn client(&self) -> &ClientHandle {
        self.inner.client()
    }

    fn label(&self) -> &'static str {
        self.inner.label()
    }

    fn platform(&self) -> Platform {
        self.inner.platform()
    }

    fn decode(&self) -> DecodeKind {
        self.inner.decode()
    }

    fn anti_cheat(&self) -> AntiCheat {
        self.inner.anti_cheat()
    }

    fn validate(&self) -> Result<(), Error> {
        self.inner.validate()
    }

    fn postprocess_response(params: &Self::Params, response: &mut ApiResponse<Self::Response>) {
        B::postprocess_response(params, response);
    }

    fn prepare(&self) -> Result<CallSpec, Error> {
        let mut spec = self.inner.prepare()?;
        spec.check_token_policy = Some(Box::new(self.policy.clone()));
        Ok(spec)
    }
}

/// Object-safe view over a builder, for dynamic dispatch.
pub trait DynRequestBuilder: Send {
    fn label(&self) -> &'static str;
    fn prepare(&self) -> Result<CallSpec, Error>;
}

impl<T> DynRequestBuilder for T
where
    T: RequestBuilder + Send,
{
    fn label(&self) -> &'static str {
        RequestBuilder::label(self)
    }

    fn prepare(&self) -> Result<CallSpec, Error> {
        RequestBuilder::prepare(self)
    }
}
