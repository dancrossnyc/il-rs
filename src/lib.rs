//! The IL Transport Protocol
//!
//! This implements the "IL" transport protocol, minus the IPv4
//! part.  It is suitable for use over a point-to-point transport.
//!
//! IL is a simple, reliable, sequenced, message-oriented
//! transport protocol designed for use over local area networks.
//! It was designed at Bell Labs for carrying RPCs using the 9P
//! protocol between machines running the Plan 9 operating system,
//! and is described by a paper in the Plan 9 Programmer's Manual:
//!
//! Dave Presotto and Phil Winterbottom. 1995. "The IL Protocol".
//! In the _Plan 9 Programmer's Manual, Vol. 2 (2nd. ed.)_, AT&T
//! Bell Laboratories, Murray Hill, NJ, 277-281.
//! https://p9f.org/sys/doc/il/il.pdf

use static_assertions::const_assert_eq;

pub const IL_IP_PROTO: u8 = 40;

/// The IL header, as defined in, "The IL Protocol".  Note that
/// multibyte sequences are read from and written to the network
/// in big-endian order.
pub struct Header {
    sum: [u8; 2],    // Checksum of header and data
    len: [u8; 2],    // Length of header and data
    typ: u8,         // IL message type
    _special: u8,    // Reserved.
    src: [u8; 2],    // Source port
    dst: [u8; 2],    // Destination port
    seq: [u8; 4],    // Sequence number
    ackseq: [u8; 4], // Acked sequence number
}
const_assert_eq!(core::mem::size_of::<Header>(), 18);

impl Header {
    pub fn checksum(&self) -> u16 {
        u16::from_be_bytes(self.sum)
    }

    pub fn msglen(&self) -> usize {
        u16::from_be_bytes(self.len).into()
    }

    pub fn typ(&self) -> Result<Type, u8> {
        Type::try_from(self.typ)
    }

    pub fn src_port(&self) -> u16 {
        u16::from_be_bytes(self.src)
    }

    pub fn dst_port(&self) -> u16 {
        u16::from_be_bytes(self.dst)
    }

    pub fn seq(&self) -> u32 {
        u32::from_be_bytes(self.seq)
    }

    pub fn acked(&self) -> u32 {
        u32::from_be_bytes(self.ackseq)
    }
}

/// The allowable message types as used in the `typ` field of
/// the IL header.
#[repr(u8)]
pub enum Type {
    Sync = 0,
    Data = 1,
    DataQuery = 2,
    Ack = 3,
    Query = 4,
    State = 5,
    Close = 6,
}

impl TryFrom<u8> for Type {
    type Error = u8;
    fn try_from(raw: u8) -> Result<Self, Self::Error> {
        match raw {
            0 => Ok(Self::Sync),
            1 => Ok(Self::Data),
            2 => Ok(Self::DataQuery),
            3 => Ok(Self::Ack),
            4 => Ok(Self::Query),
            5 => Ok(Self::State),
            6 => Ok(Self::Close),
            _ => Err(raw),
        }
    }
}

impl From<Type> for u8 {
    fn from(typ: Type) -> u8 {
        typ as u8
    }
}

/// The allowable states for a connection.  Connections always
/// start in the `Closed` state; an open initiated by a client
/// moves the connection into the `Syncer` state, while a
/// server observing a message with no active connection moves
/// to the `Syncee` state.  From these states, the client and
/// server exchange Sync and Ack messages and if negotiation
/// is successful, the connection moves to the `Established`
/// state.  Timeouts and error conditions can move a connection
/// directly back to the Closed state, while receipt of a Close
/// message transitions to the `Closing` state; once both sides
/// have exchnaged `Close` messages, the connection goes back
/// to the `Closed` state.
pub enum State {
    Closed,
    Syncer,
    Syncee,
    Established,
    Closing,
}
