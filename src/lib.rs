#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    unused_extern_crates,
    clippy::type_complexity
)]
#[rustfmt::skip]
extern crate alloc;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct NodeLimit(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DepthLimit(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct TextBudget {
    pub node_limit: NodeLimit,
    pub depth_limit: DepthLimit,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Input {
    Configure(TextBudget),
    Seed(TextBudget),
    Read,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Output {
    Configured(TextBudget),
    Seeded(TextBudget),
    Current(TextBudget),
    ConfigureRefused(TextBudget),
    Kept(TextBudget),
    SeedRefused(TextBudget),
    Unset,
}
#[rustfmt::skip]
#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]
pub trait Answering {
    fn configure(
        &self,
        text_budget: &TextBudget,
    ) -> core::result::Result<TextBudget, Output>;
    fn seed(&self, text_budget: &TextBudget) -> core::result::Result<TextBudget, Output>;
    fn read(&self) -> core::result::Result<TextBudget, Output>;
}
#[rustfmt::skip]
pub trait Answerable {
    type Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Self::Answer;
}
#[rustfmt::skip]
impl Answerable for Input {
    type Answer = Output;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Output {
        match self {
            Input::Configure(carried) => {
                nexus
                    .configure(carried)
                    .map_or_else(|refusal| refusal, Output::Configured)
            }
            Input::Seed(carried) => {
                nexus.seed(carried).map_or_else(|refusal| refusal, Output::Seeded)
            }
            Input::Read => nexus.read().map_or_else(|refusal| refusal, Output::Current),
        }
    }
}
#[rustfmt::skip]
impl ::signal::Contracted for NodeLimit {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-7170262161124084019i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for DepthLimit {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-1980007094570116458i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for TextBudget {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-5291532895349753849i64),
        &[
            <NodeLimit as ::signal::Contracted>::CONTRACT_DIGEST,
            <DepthLimit as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Input {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(4662161367168586321i64),
        &[
            <TextBudget as ::signal::Contracted>::CONTRACT_DIGEST,
            <TextBudget as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Greeting for Input {
    const GREETING: ::signal::ContractDigest = ::signal::Handshake::composed(
        <Input as ::signal::Contracted>::CONTRACT_DIGEST,
        &[<Output as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Output {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(2355713826066737364i64),
        &[
            <TextBudget as ::signal::Contracted>::CONTRACT_DIGEST,
            <TextBudget as ::signal::Contracted>::CONTRACT_DIGEST,
            <TextBudget as ::signal::Contracted>::CONTRACT_DIGEST,
            <TextBudget as ::signal::Contracted>::CONTRACT_DIGEST,
            <TextBudget as ::signal::Contracted>::CONTRACT_DIGEST,
            <TextBudget as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}

const ETHOS: &str = include_str!("../signal.ethos");
