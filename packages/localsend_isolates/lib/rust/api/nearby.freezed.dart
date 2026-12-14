// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'nearby.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$RsNearbyEvent {





@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsNearbyEvent);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
  return 'RsNearbyEvent()';
}


}

/// @nodoc
class $RsNearbyEventCopyWith<$Res>  {
$RsNearbyEventCopyWith(RsNearbyEvent _, $Res Function(RsNearbyEvent) __);
}


/// Adds pattern-matching-related methods to [RsNearbyEvent].
extension RsNearbyEventPatterns on RsNearbyEvent {
/// A variant of `map` that fallback to returning `orElse`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( RsNearbyEvent_State value)?  state,TResult Function( RsNearbyEvent_Status value)?  status,TResult Function( RsNearbyEvent_Info value)?  info,TResult Function( RsNearbyEvent_LocalIps value)?  localIps,TResult Function( RsNearbyEvent_Probe value)?  probe,TResult Function( RsNearbyEvent_Confirm value)?  confirm,TResult Function( RsNearbyEvent_TransferActive value)?  transferActive,TResult Function( RsNearbyEvent_NetworkChanged value)?  networkChanged,TResult Function( RsNearbyEvent_HotspotStart value)?  hotspotStart,TResult Function( RsNearbyEvent_HotspotStop value)?  hotspotStop,TResult Function( RsNearbyEvent_HotspotJoin value)?  hotspotJoin,TResult Function( RsNearbyEvent_HotspotLeave value)?  hotspotLeave,TResult Function( RsNearbyEvent_BluetoothWrite value)?  bluetoothWrite,TResult Function( RsNearbyEvent_BluetoothNotify value)?  bluetoothNotify,required TResult orElse(),}){
final _that = this;
switch (_that) {
case RsNearbyEvent_State() when state != null:
return state(_that);case RsNearbyEvent_Status() when status != null:
return status(_that);case RsNearbyEvent_Info() when info != null:
return info(_that);case RsNearbyEvent_LocalIps() when localIps != null:
return localIps(_that);case RsNearbyEvent_Probe() when probe != null:
return probe(_that);case RsNearbyEvent_Confirm() when confirm != null:
return confirm(_that);case RsNearbyEvent_TransferActive() when transferActive != null:
return transferActive(_that);case RsNearbyEvent_NetworkChanged() when networkChanged != null:
return networkChanged(_that);case RsNearbyEvent_HotspotStart() when hotspotStart != null:
return hotspotStart(_that);case RsNearbyEvent_HotspotStop() when hotspotStop != null:
return hotspotStop(_that);case RsNearbyEvent_HotspotJoin() when hotspotJoin != null:
return hotspotJoin(_that);case RsNearbyEvent_HotspotLeave() when hotspotLeave != null:
return hotspotLeave(_that);case RsNearbyEvent_BluetoothWrite() when bluetoothWrite != null:
return bluetoothWrite(_that);case RsNearbyEvent_BluetoothNotify() when bluetoothNotify != null:
return bluetoothNotify(_that);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// Callbacks receives the raw object, upcasted.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case final Subclass2 value:
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( RsNearbyEvent_State value)  state,required TResult Function( RsNearbyEvent_Status value)  status,required TResult Function( RsNearbyEvent_Info value)  info,required TResult Function( RsNearbyEvent_LocalIps value)  localIps,required TResult Function( RsNearbyEvent_Probe value)  probe,required TResult Function( RsNearbyEvent_Confirm value)  confirm,required TResult Function( RsNearbyEvent_TransferActive value)  transferActive,required TResult Function( RsNearbyEvent_NetworkChanged value)  networkChanged,required TResult Function( RsNearbyEvent_HotspotStart value)  hotspotStart,required TResult Function( RsNearbyEvent_HotspotStop value)  hotspotStop,required TResult Function( RsNearbyEvent_HotspotJoin value)  hotspotJoin,required TResult Function( RsNearbyEvent_HotspotLeave value)  hotspotLeave,required TResult Function( RsNearbyEvent_BluetoothWrite value)  bluetoothWrite,required TResult Function( RsNearbyEvent_BluetoothNotify value)  bluetoothNotify,}){
final _that = this;
switch (_that) {
case RsNearbyEvent_State():
return state(_that);case RsNearbyEvent_Status():
return status(_that);case RsNearbyEvent_Info():
return info(_that);case RsNearbyEvent_LocalIps():
return localIps(_that);case RsNearbyEvent_Probe():
return probe(_that);case RsNearbyEvent_Confirm():
return confirm(_that);case RsNearbyEvent_TransferActive():
return transferActive(_that);case RsNearbyEvent_NetworkChanged():
return networkChanged(_that);case RsNearbyEvent_HotspotStart():
return hotspotStart(_that);case RsNearbyEvent_HotspotStop():
return hotspotStop(_that);case RsNearbyEvent_HotspotJoin():
return hotspotJoin(_that);case RsNearbyEvent_HotspotLeave():
return hotspotLeave(_that);case RsNearbyEvent_BluetoothWrite():
return bluetoothWrite(_that);case RsNearbyEvent_BluetoothNotify():
return bluetoothNotify(_that);}
}
/// A variant of `map` that fallback to returning `null`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( RsNearbyEvent_State value)?  state,TResult? Function( RsNearbyEvent_Status value)?  status,TResult? Function( RsNearbyEvent_Info value)?  info,TResult? Function( RsNearbyEvent_LocalIps value)?  localIps,TResult? Function( RsNearbyEvent_Probe value)?  probe,TResult? Function( RsNearbyEvent_Confirm value)?  confirm,TResult? Function( RsNearbyEvent_TransferActive value)?  transferActive,TResult? Function( RsNearbyEvent_NetworkChanged value)?  networkChanged,TResult? Function( RsNearbyEvent_HotspotStart value)?  hotspotStart,TResult? Function( RsNearbyEvent_HotspotStop value)?  hotspotStop,TResult? Function( RsNearbyEvent_HotspotJoin value)?  hotspotJoin,TResult? Function( RsNearbyEvent_HotspotLeave value)?  hotspotLeave,TResult? Function( RsNearbyEvent_BluetoothWrite value)?  bluetoothWrite,TResult? Function( RsNearbyEvent_BluetoothNotify value)?  bluetoothNotify,}){
final _that = this;
switch (_that) {
case RsNearbyEvent_State() when state != null:
return state(_that);case RsNearbyEvent_Status() when status != null:
return status(_that);case RsNearbyEvent_Info() when info != null:
return info(_that);case RsNearbyEvent_LocalIps() when localIps != null:
return localIps(_that);case RsNearbyEvent_Probe() when probe != null:
return probe(_that);case RsNearbyEvent_Confirm() when confirm != null:
return confirm(_that);case RsNearbyEvent_TransferActive() when transferActive != null:
return transferActive(_that);case RsNearbyEvent_NetworkChanged() when networkChanged != null:
return networkChanged(_that);case RsNearbyEvent_HotspotStart() when hotspotStart != null:
return hotspotStart(_that);case RsNearbyEvent_HotspotStop() when hotspotStop != null:
return hotspotStop(_that);case RsNearbyEvent_HotspotJoin() when hotspotJoin != null:
return hotspotJoin(_that);case RsNearbyEvent_HotspotLeave() when hotspotLeave != null:
return hotspotLeave(_that);case RsNearbyEvent_BluetoothWrite() when bluetoothWrite != null:
return bluetoothWrite(_that);case RsNearbyEvent_BluetoothNotify() when bluetoothNotify != null:
return bluetoothNotify(_that);case _:
  return null;

}
}
/// A variant of `when` that fallback to an `orElse` callback.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( List<RsNearbyInfo> peers,  RsNearbyConnection? connection)?  state,TResult Function( bool scanning,  bool visible,  String? problem)?  status,TResult Function( BigInt request)?  info,TResult Function( BigInt request)?  localIps,TResult Function( BigInt request,  RsNearbyInfo peer,  List<String> ips)?  probe,TResult Function( BigInt request,  RsNearbyInfo peer)?  confirm,TResult Function( BigInt request,  String fingerprint)?  transferActive,TResult Function()?  networkChanged,TResult Function( BigInt request,  int port,  String ssid,  String password)?  hotspotStart,TResult Function( BigInt request)?  hotspotStop,TResult Function( BigInt request,  String ssid,  String password)?  hotspotJoin,TResult Function( BigInt request)?  hotspotLeave,TResult Function( BigInt request,  String link,  Uint8List data)?  bluetoothWrite,TResult Function( BigInt request,  Uint8List data)?  bluetoothNotify,required TResult orElse(),}) {final _that = this;
switch (_that) {
case RsNearbyEvent_State() when state != null:
return state(_that.peers,_that.connection);case RsNearbyEvent_Status() when status != null:
return status(_that.scanning,_that.visible,_that.problem);case RsNearbyEvent_Info() when info != null:
return info(_that.request);case RsNearbyEvent_LocalIps() when localIps != null:
return localIps(_that.request);case RsNearbyEvent_Probe() when probe != null:
return probe(_that.request,_that.peer,_that.ips);case RsNearbyEvent_Confirm() when confirm != null:
return confirm(_that.request,_that.peer);case RsNearbyEvent_TransferActive() when transferActive != null:
return transferActive(_that.request,_that.fingerprint);case RsNearbyEvent_NetworkChanged() when networkChanged != null:
return networkChanged();case RsNearbyEvent_HotspotStart() when hotspotStart != null:
return hotspotStart(_that.request,_that.port,_that.ssid,_that.password);case RsNearbyEvent_HotspotStop() when hotspotStop != null:
return hotspotStop(_that.request);case RsNearbyEvent_HotspotJoin() when hotspotJoin != null:
return hotspotJoin(_that.request,_that.ssid,_that.password);case RsNearbyEvent_HotspotLeave() when hotspotLeave != null:
return hotspotLeave(_that.request);case RsNearbyEvent_BluetoothWrite() when bluetoothWrite != null:
return bluetoothWrite(_that.request,_that.link,_that.data);case RsNearbyEvent_BluetoothNotify() when bluetoothNotify != null:
return bluetoothNotify(_that.request,_that.data);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// As opposed to `map`, this offers destructuring.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case Subclass2(:final field2):
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( List<RsNearbyInfo> peers,  RsNearbyConnection? connection)  state,required TResult Function( bool scanning,  bool visible,  String? problem)  status,required TResult Function( BigInt request)  info,required TResult Function( BigInt request)  localIps,required TResult Function( BigInt request,  RsNearbyInfo peer,  List<String> ips)  probe,required TResult Function( BigInt request,  RsNearbyInfo peer)  confirm,required TResult Function( BigInt request,  String fingerprint)  transferActive,required TResult Function()  networkChanged,required TResult Function( BigInt request,  int port,  String ssid,  String password)  hotspotStart,required TResult Function( BigInt request)  hotspotStop,required TResult Function( BigInt request,  String ssid,  String password)  hotspotJoin,required TResult Function( BigInt request)  hotspotLeave,required TResult Function( BigInt request,  String link,  Uint8List data)  bluetoothWrite,required TResult Function( BigInt request,  Uint8List data)  bluetoothNotify,}) {final _that = this;
switch (_that) {
case RsNearbyEvent_State():
return state(_that.peers,_that.connection);case RsNearbyEvent_Status():
return status(_that.scanning,_that.visible,_that.problem);case RsNearbyEvent_Info():
return info(_that.request);case RsNearbyEvent_LocalIps():
return localIps(_that.request);case RsNearbyEvent_Probe():
return probe(_that.request,_that.peer,_that.ips);case RsNearbyEvent_Confirm():
return confirm(_that.request,_that.peer);case RsNearbyEvent_TransferActive():
return transferActive(_that.request,_that.fingerprint);case RsNearbyEvent_NetworkChanged():
return networkChanged();case RsNearbyEvent_HotspotStart():
return hotspotStart(_that.request,_that.port,_that.ssid,_that.password);case RsNearbyEvent_HotspotStop():
return hotspotStop(_that.request);case RsNearbyEvent_HotspotJoin():
return hotspotJoin(_that.request,_that.ssid,_that.password);case RsNearbyEvent_HotspotLeave():
return hotspotLeave(_that.request);case RsNearbyEvent_BluetoothWrite():
return bluetoothWrite(_that.request,_that.link,_that.data);case RsNearbyEvent_BluetoothNotify():
return bluetoothNotify(_that.request,_that.data);}
}
/// A variant of `when` that fallback to returning `null`
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( List<RsNearbyInfo> peers,  RsNearbyConnection? connection)?  state,TResult? Function( bool scanning,  bool visible,  String? problem)?  status,TResult? Function( BigInt request)?  info,TResult? Function( BigInt request)?  localIps,TResult? Function( BigInt request,  RsNearbyInfo peer,  List<String> ips)?  probe,TResult? Function( BigInt request,  RsNearbyInfo peer)?  confirm,TResult? Function( BigInt request,  String fingerprint)?  transferActive,TResult? Function()?  networkChanged,TResult? Function( BigInt request,  int port,  String ssid,  String password)?  hotspotStart,TResult? Function( BigInt request)?  hotspotStop,TResult? Function( BigInt request,  String ssid,  String password)?  hotspotJoin,TResult? Function( BigInt request)?  hotspotLeave,TResult? Function( BigInt request,  String link,  Uint8List data)?  bluetoothWrite,TResult? Function( BigInt request,  Uint8List data)?  bluetoothNotify,}) {final _that = this;
switch (_that) {
case RsNearbyEvent_State() when state != null:
return state(_that.peers,_that.connection);case RsNearbyEvent_Status() when status != null:
return status(_that.scanning,_that.visible,_that.problem);case RsNearbyEvent_Info() when info != null:
return info(_that.request);case RsNearbyEvent_LocalIps() when localIps != null:
return localIps(_that.request);case RsNearbyEvent_Probe() when probe != null:
return probe(_that.request,_that.peer,_that.ips);case RsNearbyEvent_Confirm() when confirm != null:
return confirm(_that.request,_that.peer);case RsNearbyEvent_TransferActive() when transferActive != null:
return transferActive(_that.request,_that.fingerprint);case RsNearbyEvent_NetworkChanged() when networkChanged != null:
return networkChanged();case RsNearbyEvent_HotspotStart() when hotspotStart != null:
return hotspotStart(_that.request,_that.port,_that.ssid,_that.password);case RsNearbyEvent_HotspotStop() when hotspotStop != null:
return hotspotStop(_that.request);case RsNearbyEvent_HotspotJoin() when hotspotJoin != null:
return hotspotJoin(_that.request,_that.ssid,_that.password);case RsNearbyEvent_HotspotLeave() when hotspotLeave != null:
return hotspotLeave(_that.request);case RsNearbyEvent_BluetoothWrite() when bluetoothWrite != null:
return bluetoothWrite(_that.request,_that.link,_that.data);case RsNearbyEvent_BluetoothNotify() when bluetoothNotify != null:
return bluetoothNotify(_that.request,_that.data);case _:
  return null;

}
}

}

/// @nodoc


class RsNearbyEvent_State extends RsNearbyEvent {
  const RsNearbyEvent_State({required final  List<RsNearbyInfo> peers, this.connection}): _peers = peers,super._();
  

 final  List<RsNearbyInfo> _peers;
 List<RsNearbyInfo> get peers {
  if (_peers is EqualUnmodifiableListView) return _peers;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_peers);
}

 final  RsNearbyConnection? connection;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsNearbyEvent_StateCopyWith<RsNearbyEvent_State> get copyWith => _$RsNearbyEvent_StateCopyWithImpl<RsNearbyEvent_State>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsNearbyEvent_State&&const DeepCollectionEquality().equals(other._peers, _peers)&&(identical(other.connection, connection) || other.connection == connection));
}


@override
int get hashCode => Object.hash(runtimeType,const DeepCollectionEquality().hash(_peers),connection);

@override
String toString() {
  return 'RsNearbyEvent.state(peers: $peers, connection: $connection)';
}


}

/// @nodoc
abstract mixin class $RsNearbyEvent_StateCopyWith<$Res> implements $RsNearbyEventCopyWith<$Res> {
  factory $RsNearbyEvent_StateCopyWith(RsNearbyEvent_State value, $Res Function(RsNearbyEvent_State) _then) = _$RsNearbyEvent_StateCopyWithImpl;
@useResult
$Res call({
 List<RsNearbyInfo> peers, RsNearbyConnection? connection
});




}
/// @nodoc
class _$RsNearbyEvent_StateCopyWithImpl<$Res>
    implements $RsNearbyEvent_StateCopyWith<$Res> {
  _$RsNearbyEvent_StateCopyWithImpl(this._self, this._then);

  final RsNearbyEvent_State _self;
  final $Res Function(RsNearbyEvent_State) _then;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? peers = null,Object? connection = freezed,}) {
  return _then(RsNearbyEvent_State(
peers: null == peers ? _self._peers : peers // ignore: cast_nullable_to_non_nullable
as List<RsNearbyInfo>,connection: freezed == connection ? _self.connection : connection // ignore: cast_nullable_to_non_nullable
as RsNearbyConnection?,
  ));
}


}

/// @nodoc


class RsNearbyEvent_Status extends RsNearbyEvent {
  const RsNearbyEvent_Status({required this.scanning, required this.visible, this.problem}): super._();
  

 final  bool scanning;
 final  bool visible;
 final  String? problem;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsNearbyEvent_StatusCopyWith<RsNearbyEvent_Status> get copyWith => _$RsNearbyEvent_StatusCopyWithImpl<RsNearbyEvent_Status>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsNearbyEvent_Status&&(identical(other.scanning, scanning) || other.scanning == scanning)&&(identical(other.visible, visible) || other.visible == visible)&&(identical(other.problem, problem) || other.problem == problem));
}


@override
int get hashCode => Object.hash(runtimeType,scanning,visible,problem);

@override
String toString() {
  return 'RsNearbyEvent.status(scanning: $scanning, visible: $visible, problem: $problem)';
}


}

/// @nodoc
abstract mixin class $RsNearbyEvent_StatusCopyWith<$Res> implements $RsNearbyEventCopyWith<$Res> {
  factory $RsNearbyEvent_StatusCopyWith(RsNearbyEvent_Status value, $Res Function(RsNearbyEvent_Status) _then) = _$RsNearbyEvent_StatusCopyWithImpl;
@useResult
$Res call({
 bool scanning, bool visible, String? problem
});




}
/// @nodoc
class _$RsNearbyEvent_StatusCopyWithImpl<$Res>
    implements $RsNearbyEvent_StatusCopyWith<$Res> {
  _$RsNearbyEvent_StatusCopyWithImpl(this._self, this._then);

  final RsNearbyEvent_Status _self;
  final $Res Function(RsNearbyEvent_Status) _then;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? scanning = null,Object? visible = null,Object? problem = freezed,}) {
  return _then(RsNearbyEvent_Status(
scanning: null == scanning ? _self.scanning : scanning // ignore: cast_nullable_to_non_nullable
as bool,visible: null == visible ? _self.visible : visible // ignore: cast_nullable_to_non_nullable
as bool,problem: freezed == problem ? _self.problem : problem // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}


}

/// @nodoc


class RsNearbyEvent_Info extends RsNearbyEvent {
  const RsNearbyEvent_Info({required this.request}): super._();
  

 final  BigInt request;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsNearbyEvent_InfoCopyWith<RsNearbyEvent_Info> get copyWith => _$RsNearbyEvent_InfoCopyWithImpl<RsNearbyEvent_Info>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsNearbyEvent_Info&&(identical(other.request, request) || other.request == request));
}


@override
int get hashCode => Object.hash(runtimeType,request);

@override
String toString() {
  return 'RsNearbyEvent.info(request: $request)';
}


}

/// @nodoc
abstract mixin class $RsNearbyEvent_InfoCopyWith<$Res> implements $RsNearbyEventCopyWith<$Res> {
  factory $RsNearbyEvent_InfoCopyWith(RsNearbyEvent_Info value, $Res Function(RsNearbyEvent_Info) _then) = _$RsNearbyEvent_InfoCopyWithImpl;
@useResult
$Res call({
 BigInt request
});




}
/// @nodoc
class _$RsNearbyEvent_InfoCopyWithImpl<$Res>
    implements $RsNearbyEvent_InfoCopyWith<$Res> {
  _$RsNearbyEvent_InfoCopyWithImpl(this._self, this._then);

  final RsNearbyEvent_Info _self;
  final $Res Function(RsNearbyEvent_Info) _then;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? request = null,}) {
  return _then(RsNearbyEvent_Info(
request: null == request ? _self.request : request // ignore: cast_nullable_to_non_nullable
as BigInt,
  ));
}


}

/// @nodoc


class RsNearbyEvent_LocalIps extends RsNearbyEvent {
  const RsNearbyEvent_LocalIps({required this.request}): super._();
  

 final  BigInt request;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsNearbyEvent_LocalIpsCopyWith<RsNearbyEvent_LocalIps> get copyWith => _$RsNearbyEvent_LocalIpsCopyWithImpl<RsNearbyEvent_LocalIps>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsNearbyEvent_LocalIps&&(identical(other.request, request) || other.request == request));
}


@override
int get hashCode => Object.hash(runtimeType,request);

@override
String toString() {
  return 'RsNearbyEvent.localIps(request: $request)';
}


}

/// @nodoc
abstract mixin class $RsNearbyEvent_LocalIpsCopyWith<$Res> implements $RsNearbyEventCopyWith<$Res> {
  factory $RsNearbyEvent_LocalIpsCopyWith(RsNearbyEvent_LocalIps value, $Res Function(RsNearbyEvent_LocalIps) _then) = _$RsNearbyEvent_LocalIpsCopyWithImpl;
@useResult
$Res call({
 BigInt request
});




}
/// @nodoc
class _$RsNearbyEvent_LocalIpsCopyWithImpl<$Res>
    implements $RsNearbyEvent_LocalIpsCopyWith<$Res> {
  _$RsNearbyEvent_LocalIpsCopyWithImpl(this._self, this._then);

  final RsNearbyEvent_LocalIps _self;
  final $Res Function(RsNearbyEvent_LocalIps) _then;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? request = null,}) {
  return _then(RsNearbyEvent_LocalIps(
request: null == request ? _self.request : request // ignore: cast_nullable_to_non_nullable
as BigInt,
  ));
}


}

/// @nodoc


class RsNearbyEvent_Probe extends RsNearbyEvent {
  const RsNearbyEvent_Probe({required this.request, required this.peer, required final  List<String> ips}): _ips = ips,super._();
  

 final  BigInt request;
 final  RsNearbyInfo peer;
 final  List<String> _ips;
 List<String> get ips {
  if (_ips is EqualUnmodifiableListView) return _ips;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_ips);
}


/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsNearbyEvent_ProbeCopyWith<RsNearbyEvent_Probe> get copyWith => _$RsNearbyEvent_ProbeCopyWithImpl<RsNearbyEvent_Probe>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsNearbyEvent_Probe&&(identical(other.request, request) || other.request == request)&&(identical(other.peer, peer) || other.peer == peer)&&const DeepCollectionEquality().equals(other._ips, _ips));
}


@override
int get hashCode => Object.hash(runtimeType,request,peer,const DeepCollectionEquality().hash(_ips));

@override
String toString() {
  return 'RsNearbyEvent.probe(request: $request, peer: $peer, ips: $ips)';
}


}

/// @nodoc
abstract mixin class $RsNearbyEvent_ProbeCopyWith<$Res> implements $RsNearbyEventCopyWith<$Res> {
  factory $RsNearbyEvent_ProbeCopyWith(RsNearbyEvent_Probe value, $Res Function(RsNearbyEvent_Probe) _then) = _$RsNearbyEvent_ProbeCopyWithImpl;
@useResult
$Res call({
 BigInt request, RsNearbyInfo peer, List<String> ips
});




}
/// @nodoc
class _$RsNearbyEvent_ProbeCopyWithImpl<$Res>
    implements $RsNearbyEvent_ProbeCopyWith<$Res> {
  _$RsNearbyEvent_ProbeCopyWithImpl(this._self, this._then);

  final RsNearbyEvent_Probe _self;
  final $Res Function(RsNearbyEvent_Probe) _then;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? request = null,Object? peer = null,Object? ips = null,}) {
  return _then(RsNearbyEvent_Probe(
request: null == request ? _self.request : request // ignore: cast_nullable_to_non_nullable
as BigInt,peer: null == peer ? _self.peer : peer // ignore: cast_nullable_to_non_nullable
as RsNearbyInfo,ips: null == ips ? _self._ips : ips // ignore: cast_nullable_to_non_nullable
as List<String>,
  ));
}


}

/// @nodoc


class RsNearbyEvent_Confirm extends RsNearbyEvent {
  const RsNearbyEvent_Confirm({required this.request, required this.peer}): super._();
  

 final  BigInt request;
 final  RsNearbyInfo peer;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsNearbyEvent_ConfirmCopyWith<RsNearbyEvent_Confirm> get copyWith => _$RsNearbyEvent_ConfirmCopyWithImpl<RsNearbyEvent_Confirm>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsNearbyEvent_Confirm&&(identical(other.request, request) || other.request == request)&&(identical(other.peer, peer) || other.peer == peer));
}


@override
int get hashCode => Object.hash(runtimeType,request,peer);

@override
String toString() {
  return 'RsNearbyEvent.confirm(request: $request, peer: $peer)';
}


}

/// @nodoc
abstract mixin class $RsNearbyEvent_ConfirmCopyWith<$Res> implements $RsNearbyEventCopyWith<$Res> {
  factory $RsNearbyEvent_ConfirmCopyWith(RsNearbyEvent_Confirm value, $Res Function(RsNearbyEvent_Confirm) _then) = _$RsNearbyEvent_ConfirmCopyWithImpl;
@useResult
$Res call({
 BigInt request, RsNearbyInfo peer
});




}
/// @nodoc
class _$RsNearbyEvent_ConfirmCopyWithImpl<$Res>
    implements $RsNearbyEvent_ConfirmCopyWith<$Res> {
  _$RsNearbyEvent_ConfirmCopyWithImpl(this._self, this._then);

  final RsNearbyEvent_Confirm _self;
  final $Res Function(RsNearbyEvent_Confirm) _then;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? request = null,Object? peer = null,}) {
  return _then(RsNearbyEvent_Confirm(
request: null == request ? _self.request : request // ignore: cast_nullable_to_non_nullable
as BigInt,peer: null == peer ? _self.peer : peer // ignore: cast_nullable_to_non_nullable
as RsNearbyInfo,
  ));
}


}

/// @nodoc


class RsNearbyEvent_TransferActive extends RsNearbyEvent {
  const RsNearbyEvent_TransferActive({required this.request, required this.fingerprint}): super._();
  

 final  BigInt request;
 final  String fingerprint;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsNearbyEvent_TransferActiveCopyWith<RsNearbyEvent_TransferActive> get copyWith => _$RsNearbyEvent_TransferActiveCopyWithImpl<RsNearbyEvent_TransferActive>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsNearbyEvent_TransferActive&&(identical(other.request, request) || other.request == request)&&(identical(other.fingerprint, fingerprint) || other.fingerprint == fingerprint));
}


@override
int get hashCode => Object.hash(runtimeType,request,fingerprint);

@override
String toString() {
  return 'RsNearbyEvent.transferActive(request: $request, fingerprint: $fingerprint)';
}


}

/// @nodoc
abstract mixin class $RsNearbyEvent_TransferActiveCopyWith<$Res> implements $RsNearbyEventCopyWith<$Res> {
  factory $RsNearbyEvent_TransferActiveCopyWith(RsNearbyEvent_TransferActive value, $Res Function(RsNearbyEvent_TransferActive) _then) = _$RsNearbyEvent_TransferActiveCopyWithImpl;
@useResult
$Res call({
 BigInt request, String fingerprint
});




}
/// @nodoc
class _$RsNearbyEvent_TransferActiveCopyWithImpl<$Res>
    implements $RsNearbyEvent_TransferActiveCopyWith<$Res> {
  _$RsNearbyEvent_TransferActiveCopyWithImpl(this._self, this._then);

  final RsNearbyEvent_TransferActive _self;
  final $Res Function(RsNearbyEvent_TransferActive) _then;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? request = null,Object? fingerprint = null,}) {
  return _then(RsNearbyEvent_TransferActive(
request: null == request ? _self.request : request // ignore: cast_nullable_to_non_nullable
as BigInt,fingerprint: null == fingerprint ? _self.fingerprint : fingerprint // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class RsNearbyEvent_NetworkChanged extends RsNearbyEvent {
  const RsNearbyEvent_NetworkChanged(): super._();
  






@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsNearbyEvent_NetworkChanged);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
  return 'RsNearbyEvent.networkChanged()';
}


}




/// @nodoc


class RsNearbyEvent_HotspotStart extends RsNearbyEvent {
  const RsNearbyEvent_HotspotStart({required this.request, required this.port, required this.ssid, required this.password}): super._();
  

 final  BigInt request;
 final  int port;
 final  String ssid;
 final  String password;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsNearbyEvent_HotspotStartCopyWith<RsNearbyEvent_HotspotStart> get copyWith => _$RsNearbyEvent_HotspotStartCopyWithImpl<RsNearbyEvent_HotspotStart>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsNearbyEvent_HotspotStart&&(identical(other.request, request) || other.request == request)&&(identical(other.port, port) || other.port == port)&&(identical(other.ssid, ssid) || other.ssid == ssid)&&(identical(other.password, password) || other.password == password));
}


@override
int get hashCode => Object.hash(runtimeType,request,port,ssid,password);

@override
String toString() {
  return 'RsNearbyEvent.hotspotStart(request: $request, port: $port, ssid: $ssid, password: $password)';
}


}

/// @nodoc
abstract mixin class $RsNearbyEvent_HotspotStartCopyWith<$Res> implements $RsNearbyEventCopyWith<$Res> {
  factory $RsNearbyEvent_HotspotStartCopyWith(RsNearbyEvent_HotspotStart value, $Res Function(RsNearbyEvent_HotspotStart) _then) = _$RsNearbyEvent_HotspotStartCopyWithImpl;
@useResult
$Res call({
 BigInt request, int port, String ssid, String password
});




}
/// @nodoc
class _$RsNearbyEvent_HotspotStartCopyWithImpl<$Res>
    implements $RsNearbyEvent_HotspotStartCopyWith<$Res> {
  _$RsNearbyEvent_HotspotStartCopyWithImpl(this._self, this._then);

  final RsNearbyEvent_HotspotStart _self;
  final $Res Function(RsNearbyEvent_HotspotStart) _then;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? request = null,Object? port = null,Object? ssid = null,Object? password = null,}) {
  return _then(RsNearbyEvent_HotspotStart(
request: null == request ? _self.request : request // ignore: cast_nullable_to_non_nullable
as BigInt,port: null == port ? _self.port : port // ignore: cast_nullable_to_non_nullable
as int,ssid: null == ssid ? _self.ssid : ssid // ignore: cast_nullable_to_non_nullable
as String,password: null == password ? _self.password : password // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class RsNearbyEvent_HotspotStop extends RsNearbyEvent {
  const RsNearbyEvent_HotspotStop({required this.request}): super._();
  

 final  BigInt request;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsNearbyEvent_HotspotStopCopyWith<RsNearbyEvent_HotspotStop> get copyWith => _$RsNearbyEvent_HotspotStopCopyWithImpl<RsNearbyEvent_HotspotStop>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsNearbyEvent_HotspotStop&&(identical(other.request, request) || other.request == request));
}


@override
int get hashCode => Object.hash(runtimeType,request);

@override
String toString() {
  return 'RsNearbyEvent.hotspotStop(request: $request)';
}


}

/// @nodoc
abstract mixin class $RsNearbyEvent_HotspotStopCopyWith<$Res> implements $RsNearbyEventCopyWith<$Res> {
  factory $RsNearbyEvent_HotspotStopCopyWith(RsNearbyEvent_HotspotStop value, $Res Function(RsNearbyEvent_HotspotStop) _then) = _$RsNearbyEvent_HotspotStopCopyWithImpl;
@useResult
$Res call({
 BigInt request
});




}
/// @nodoc
class _$RsNearbyEvent_HotspotStopCopyWithImpl<$Res>
    implements $RsNearbyEvent_HotspotStopCopyWith<$Res> {
  _$RsNearbyEvent_HotspotStopCopyWithImpl(this._self, this._then);

  final RsNearbyEvent_HotspotStop _self;
  final $Res Function(RsNearbyEvent_HotspotStop) _then;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? request = null,}) {
  return _then(RsNearbyEvent_HotspotStop(
request: null == request ? _self.request : request // ignore: cast_nullable_to_non_nullable
as BigInt,
  ));
}


}

/// @nodoc


class RsNearbyEvent_HotspotJoin extends RsNearbyEvent {
  const RsNearbyEvent_HotspotJoin({required this.request, required this.ssid, required this.password}): super._();
  

 final  BigInt request;
 final  String ssid;
 final  String password;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsNearbyEvent_HotspotJoinCopyWith<RsNearbyEvent_HotspotJoin> get copyWith => _$RsNearbyEvent_HotspotJoinCopyWithImpl<RsNearbyEvent_HotspotJoin>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsNearbyEvent_HotspotJoin&&(identical(other.request, request) || other.request == request)&&(identical(other.ssid, ssid) || other.ssid == ssid)&&(identical(other.password, password) || other.password == password));
}


@override
int get hashCode => Object.hash(runtimeType,request,ssid,password);

@override
String toString() {
  return 'RsNearbyEvent.hotspotJoin(request: $request, ssid: $ssid, password: $password)';
}


}

/// @nodoc
abstract mixin class $RsNearbyEvent_HotspotJoinCopyWith<$Res> implements $RsNearbyEventCopyWith<$Res> {
  factory $RsNearbyEvent_HotspotJoinCopyWith(RsNearbyEvent_HotspotJoin value, $Res Function(RsNearbyEvent_HotspotJoin) _then) = _$RsNearbyEvent_HotspotJoinCopyWithImpl;
@useResult
$Res call({
 BigInt request, String ssid, String password
});




}
/// @nodoc
class _$RsNearbyEvent_HotspotJoinCopyWithImpl<$Res>
    implements $RsNearbyEvent_HotspotJoinCopyWith<$Res> {
  _$RsNearbyEvent_HotspotJoinCopyWithImpl(this._self, this._then);

  final RsNearbyEvent_HotspotJoin _self;
  final $Res Function(RsNearbyEvent_HotspotJoin) _then;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? request = null,Object? ssid = null,Object? password = null,}) {
  return _then(RsNearbyEvent_HotspotJoin(
request: null == request ? _self.request : request // ignore: cast_nullable_to_non_nullable
as BigInt,ssid: null == ssid ? _self.ssid : ssid // ignore: cast_nullable_to_non_nullable
as String,password: null == password ? _self.password : password // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class RsNearbyEvent_HotspotLeave extends RsNearbyEvent {
  const RsNearbyEvent_HotspotLeave({required this.request}): super._();
  

 final  BigInt request;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsNearbyEvent_HotspotLeaveCopyWith<RsNearbyEvent_HotspotLeave> get copyWith => _$RsNearbyEvent_HotspotLeaveCopyWithImpl<RsNearbyEvent_HotspotLeave>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsNearbyEvent_HotspotLeave&&(identical(other.request, request) || other.request == request));
}


@override
int get hashCode => Object.hash(runtimeType,request);

@override
String toString() {
  return 'RsNearbyEvent.hotspotLeave(request: $request)';
}


}

/// @nodoc
abstract mixin class $RsNearbyEvent_HotspotLeaveCopyWith<$Res> implements $RsNearbyEventCopyWith<$Res> {
  factory $RsNearbyEvent_HotspotLeaveCopyWith(RsNearbyEvent_HotspotLeave value, $Res Function(RsNearbyEvent_HotspotLeave) _then) = _$RsNearbyEvent_HotspotLeaveCopyWithImpl;
@useResult
$Res call({
 BigInt request
});




}
/// @nodoc
class _$RsNearbyEvent_HotspotLeaveCopyWithImpl<$Res>
    implements $RsNearbyEvent_HotspotLeaveCopyWith<$Res> {
  _$RsNearbyEvent_HotspotLeaveCopyWithImpl(this._self, this._then);

  final RsNearbyEvent_HotspotLeave _self;
  final $Res Function(RsNearbyEvent_HotspotLeave) _then;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? request = null,}) {
  return _then(RsNearbyEvent_HotspotLeave(
request: null == request ? _self.request : request // ignore: cast_nullable_to_non_nullable
as BigInt,
  ));
}


}

/// @nodoc


class RsNearbyEvent_BluetoothWrite extends RsNearbyEvent {
  const RsNearbyEvent_BluetoothWrite({required this.request, required this.link, required this.data}): super._();
  

 final  BigInt request;
 final  String link;
 final  Uint8List data;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsNearbyEvent_BluetoothWriteCopyWith<RsNearbyEvent_BluetoothWrite> get copyWith => _$RsNearbyEvent_BluetoothWriteCopyWithImpl<RsNearbyEvent_BluetoothWrite>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsNearbyEvent_BluetoothWrite&&(identical(other.request, request) || other.request == request)&&(identical(other.link, link) || other.link == link)&&const DeepCollectionEquality().equals(other.data, data));
}


@override
int get hashCode => Object.hash(runtimeType,request,link,const DeepCollectionEquality().hash(data));

@override
String toString() {
  return 'RsNearbyEvent.bluetoothWrite(request: $request, link: $link, data: $data)';
}


}

/// @nodoc
abstract mixin class $RsNearbyEvent_BluetoothWriteCopyWith<$Res> implements $RsNearbyEventCopyWith<$Res> {
  factory $RsNearbyEvent_BluetoothWriteCopyWith(RsNearbyEvent_BluetoothWrite value, $Res Function(RsNearbyEvent_BluetoothWrite) _then) = _$RsNearbyEvent_BluetoothWriteCopyWithImpl;
@useResult
$Res call({
 BigInt request, String link, Uint8List data
});




}
/// @nodoc
class _$RsNearbyEvent_BluetoothWriteCopyWithImpl<$Res>
    implements $RsNearbyEvent_BluetoothWriteCopyWith<$Res> {
  _$RsNearbyEvent_BluetoothWriteCopyWithImpl(this._self, this._then);

  final RsNearbyEvent_BluetoothWrite _self;
  final $Res Function(RsNearbyEvent_BluetoothWrite) _then;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? request = null,Object? link = null,Object? data = null,}) {
  return _then(RsNearbyEvent_BluetoothWrite(
request: null == request ? _self.request : request // ignore: cast_nullable_to_non_nullable
as BigInt,link: null == link ? _self.link : link // ignore: cast_nullable_to_non_nullable
as String,data: null == data ? _self.data : data // ignore: cast_nullable_to_non_nullable
as Uint8List,
  ));
}


}

/// @nodoc


class RsNearbyEvent_BluetoothNotify extends RsNearbyEvent {
  const RsNearbyEvent_BluetoothNotify({required this.request, required this.data}): super._();
  

 final  BigInt request;
 final  Uint8List data;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsNearbyEvent_BluetoothNotifyCopyWith<RsNearbyEvent_BluetoothNotify> get copyWith => _$RsNearbyEvent_BluetoothNotifyCopyWithImpl<RsNearbyEvent_BluetoothNotify>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsNearbyEvent_BluetoothNotify&&(identical(other.request, request) || other.request == request)&&const DeepCollectionEquality().equals(other.data, data));
}


@override
int get hashCode => Object.hash(runtimeType,request,const DeepCollectionEquality().hash(data));

@override
String toString() {
  return 'RsNearbyEvent.bluetoothNotify(request: $request, data: $data)';
}


}

/// @nodoc
abstract mixin class $RsNearbyEvent_BluetoothNotifyCopyWith<$Res> implements $RsNearbyEventCopyWith<$Res> {
  factory $RsNearbyEvent_BluetoothNotifyCopyWith(RsNearbyEvent_BluetoothNotify value, $Res Function(RsNearbyEvent_BluetoothNotify) _then) = _$RsNearbyEvent_BluetoothNotifyCopyWithImpl;
@useResult
$Res call({
 BigInt request, Uint8List data
});




}
/// @nodoc
class _$RsNearbyEvent_BluetoothNotifyCopyWithImpl<$Res>
    implements $RsNearbyEvent_BluetoothNotifyCopyWith<$Res> {
  _$RsNearbyEvent_BluetoothNotifyCopyWithImpl(this._self, this._then);

  final RsNearbyEvent_BluetoothNotify _self;
  final $Res Function(RsNearbyEvent_BluetoothNotify) _then;

/// Create a copy of RsNearbyEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? request = null,Object? data = null,}) {
  return _then(RsNearbyEvent_BluetoothNotify(
request: null == request ? _self.request : request // ignore: cast_nullable_to_non_nullable
as BigInt,data: null == data ? _self.data : data // ignore: cast_nullable_to_non_nullable
as Uint8List,
  ));
}


}

/// @nodoc
mixin _$RsNearbyHostResult {





@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsNearbyHostResult);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
  return 'RsNearbyHostResult()';
}


}

/// @nodoc
class $RsNearbyHostResultCopyWith<$Res>  {
$RsNearbyHostResultCopyWith(RsNearbyHostResult _, $Res Function(RsNearbyHostResult) __);
}


/// Adds pattern-matching-related methods to [RsNearbyHostResult].
extension RsNearbyHostResultPatterns on RsNearbyHostResult {
/// A variant of `map` that fallback to returning `orElse`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( RsNearbyHostResult_Hosting value)?  hosting,TResult Function( RsNearbyHostResult_Failed value)?  failed,required TResult orElse(),}){
final _that = this;
switch (_that) {
case RsNearbyHostResult_Hosting() when hosting != null:
return hosting(_that);case RsNearbyHostResult_Failed() when failed != null:
return failed(_that);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// Callbacks receives the raw object, upcasted.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case final Subclass2 value:
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( RsNearbyHostResult_Hosting value)  hosting,required TResult Function( RsNearbyHostResult_Failed value)  failed,}){
final _that = this;
switch (_that) {
case RsNearbyHostResult_Hosting():
return hosting(_that);case RsNearbyHostResult_Failed():
return failed(_that);}
}
/// A variant of `map` that fallback to returning `null`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( RsNearbyHostResult_Hosting value)?  hosting,TResult? Function( RsNearbyHostResult_Failed value)?  failed,}){
final _that = this;
switch (_that) {
case RsNearbyHostResult_Hosting() when hosting != null:
return hosting(_that);case RsNearbyHostResult_Failed() when failed != null:
return failed(_that);case _:
  return null;

}
}
/// A variant of `when` that fallback to an `orElse` callback.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( RsNearbyHotspot hotspot)?  hosting,TResult Function( RsNearbyFailure failure)?  failed,required TResult orElse(),}) {final _that = this;
switch (_that) {
case RsNearbyHostResult_Hosting() when hosting != null:
return hosting(_that.hotspot);case RsNearbyHostResult_Failed() when failed != null:
return failed(_that.failure);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// As opposed to `map`, this offers destructuring.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case Subclass2(:final field2):
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( RsNearbyHotspot hotspot)  hosting,required TResult Function( RsNearbyFailure failure)  failed,}) {final _that = this;
switch (_that) {
case RsNearbyHostResult_Hosting():
return hosting(_that.hotspot);case RsNearbyHostResult_Failed():
return failed(_that.failure);}
}
/// A variant of `when` that fallback to returning `null`
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( RsNearbyHotspot hotspot)?  hosting,TResult? Function( RsNearbyFailure failure)?  failed,}) {final _that = this;
switch (_that) {
case RsNearbyHostResult_Hosting() when hosting != null:
return hosting(_that.hotspot);case RsNearbyHostResult_Failed() when failed != null:
return failed(_that.failure);case _:
  return null;

}
}

}

/// @nodoc


class RsNearbyHostResult_Hosting extends RsNearbyHostResult {
  const RsNearbyHostResult_Hosting({required this.hotspot}): super._();
  

 final  RsNearbyHotspot hotspot;

/// Create a copy of RsNearbyHostResult
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsNearbyHostResult_HostingCopyWith<RsNearbyHostResult_Hosting> get copyWith => _$RsNearbyHostResult_HostingCopyWithImpl<RsNearbyHostResult_Hosting>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsNearbyHostResult_Hosting&&(identical(other.hotspot, hotspot) || other.hotspot == hotspot));
}


@override
int get hashCode => Object.hash(runtimeType,hotspot);

@override
String toString() {
  return 'RsNearbyHostResult.hosting(hotspot: $hotspot)';
}


}

/// @nodoc
abstract mixin class $RsNearbyHostResult_HostingCopyWith<$Res> implements $RsNearbyHostResultCopyWith<$Res> {
  factory $RsNearbyHostResult_HostingCopyWith(RsNearbyHostResult_Hosting value, $Res Function(RsNearbyHostResult_Hosting) _then) = _$RsNearbyHostResult_HostingCopyWithImpl;
@useResult
$Res call({
 RsNearbyHotspot hotspot
});




}
/// @nodoc
class _$RsNearbyHostResult_HostingCopyWithImpl<$Res>
    implements $RsNearbyHostResult_HostingCopyWith<$Res> {
  _$RsNearbyHostResult_HostingCopyWithImpl(this._self, this._then);

  final RsNearbyHostResult_Hosting _self;
  final $Res Function(RsNearbyHostResult_Hosting) _then;

/// Create a copy of RsNearbyHostResult
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? hotspot = null,}) {
  return _then(RsNearbyHostResult_Hosting(
hotspot: null == hotspot ? _self.hotspot : hotspot // ignore: cast_nullable_to_non_nullable
as RsNearbyHotspot,
  ));
}


}

/// @nodoc


class RsNearbyHostResult_Failed extends RsNearbyHostResult {
  const RsNearbyHostResult_Failed({required this.failure}): super._();
  

 final  RsNearbyFailure failure;

/// Create a copy of RsNearbyHostResult
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsNearbyHostResult_FailedCopyWith<RsNearbyHostResult_Failed> get copyWith => _$RsNearbyHostResult_FailedCopyWithImpl<RsNearbyHostResult_Failed>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsNearbyHostResult_Failed&&(identical(other.failure, failure) || other.failure == failure));
}


@override
int get hashCode => Object.hash(runtimeType,failure);

@override
String toString() {
  return 'RsNearbyHostResult.failed(failure: $failure)';
}


}

/// @nodoc
abstract mixin class $RsNearbyHostResult_FailedCopyWith<$Res> implements $RsNearbyHostResultCopyWith<$Res> {
  factory $RsNearbyHostResult_FailedCopyWith(RsNearbyHostResult_Failed value, $Res Function(RsNearbyHostResult_Failed) _then) = _$RsNearbyHostResult_FailedCopyWithImpl;
@useResult
$Res call({
 RsNearbyFailure failure
});




}
/// @nodoc
class _$RsNearbyHostResult_FailedCopyWithImpl<$Res>
    implements $RsNearbyHostResult_FailedCopyWith<$Res> {
  _$RsNearbyHostResult_FailedCopyWithImpl(this._self, this._then);

  final RsNearbyHostResult_Failed _self;
  final $Res Function(RsNearbyHostResult_Failed) _then;

/// Create a copy of RsNearbyHostResult
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? failure = null,}) {
  return _then(RsNearbyHostResult_Failed(
failure: null == failure ? _self.failure : failure // ignore: cast_nullable_to_non_nullable
as RsNearbyFailure,
  ));
}


}

/// @nodoc
mixin _$RsNearbyResult {





@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsNearbyResult);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
  return 'RsNearbyResult()';
}


}

/// @nodoc
class $RsNearbyResultCopyWith<$Res>  {
$RsNearbyResultCopyWith(RsNearbyResult _, $Res Function(RsNearbyResult) __);
}


/// Adds pattern-matching-related methods to [RsNearbyResult].
extension RsNearbyResultPatterns on RsNearbyResult {
/// A variant of `map` that fallback to returning `orElse`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( RsNearbyResult_Connected value)?  connected,TResult Function( RsNearbyResult_Failed value)?  failed,required TResult orElse(),}){
final _that = this;
switch (_that) {
case RsNearbyResult_Connected() when connected != null:
return connected(_that);case RsNearbyResult_Failed() when failed != null:
return failed(_that);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// Callbacks receives the raw object, upcasted.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case final Subclass2 value:
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( RsNearbyResult_Connected value)  connected,required TResult Function( RsNearbyResult_Failed value)  failed,}){
final _that = this;
switch (_that) {
case RsNearbyResult_Connected():
return connected(_that);case RsNearbyResult_Failed():
return failed(_that);}
}
/// A variant of `map` that fallback to returning `null`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( RsNearbyResult_Connected value)?  connected,TResult? Function( RsNearbyResult_Failed value)?  failed,}){
final _that = this;
switch (_that) {
case RsNearbyResult_Connected() when connected != null:
return connected(_that);case RsNearbyResult_Failed() when failed != null:
return failed(_that);case _:
  return null;

}
}
/// A variant of `when` that fallback to an `orElse` callback.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( String ip)?  connected,TResult Function( RsNearbyFailure failure)?  failed,required TResult orElse(),}) {final _that = this;
switch (_that) {
case RsNearbyResult_Connected() when connected != null:
return connected(_that.ip);case RsNearbyResult_Failed() when failed != null:
return failed(_that.failure);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// As opposed to `map`, this offers destructuring.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case Subclass2(:final field2):
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( String ip)  connected,required TResult Function( RsNearbyFailure failure)  failed,}) {final _that = this;
switch (_that) {
case RsNearbyResult_Connected():
return connected(_that.ip);case RsNearbyResult_Failed():
return failed(_that.failure);}
}
/// A variant of `when` that fallback to returning `null`
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( String ip)?  connected,TResult? Function( RsNearbyFailure failure)?  failed,}) {final _that = this;
switch (_that) {
case RsNearbyResult_Connected() when connected != null:
return connected(_that.ip);case RsNearbyResult_Failed() when failed != null:
return failed(_that.failure);case _:
  return null;

}
}

}

/// @nodoc


class RsNearbyResult_Connected extends RsNearbyResult {
  const RsNearbyResult_Connected({required this.ip}): super._();
  

 final  String ip;

/// Create a copy of RsNearbyResult
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsNearbyResult_ConnectedCopyWith<RsNearbyResult_Connected> get copyWith => _$RsNearbyResult_ConnectedCopyWithImpl<RsNearbyResult_Connected>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsNearbyResult_Connected&&(identical(other.ip, ip) || other.ip == ip));
}


@override
int get hashCode => Object.hash(runtimeType,ip);

@override
String toString() {
  return 'RsNearbyResult.connected(ip: $ip)';
}


}

/// @nodoc
abstract mixin class $RsNearbyResult_ConnectedCopyWith<$Res> implements $RsNearbyResultCopyWith<$Res> {
  factory $RsNearbyResult_ConnectedCopyWith(RsNearbyResult_Connected value, $Res Function(RsNearbyResult_Connected) _then) = _$RsNearbyResult_ConnectedCopyWithImpl;
@useResult
$Res call({
 String ip
});




}
/// @nodoc
class _$RsNearbyResult_ConnectedCopyWithImpl<$Res>
    implements $RsNearbyResult_ConnectedCopyWith<$Res> {
  _$RsNearbyResult_ConnectedCopyWithImpl(this._self, this._then);

  final RsNearbyResult_Connected _self;
  final $Res Function(RsNearbyResult_Connected) _then;

/// Create a copy of RsNearbyResult
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? ip = null,}) {
  return _then(RsNearbyResult_Connected(
ip: null == ip ? _self.ip : ip // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class RsNearbyResult_Failed extends RsNearbyResult {
  const RsNearbyResult_Failed({required this.failure}): super._();
  

 final  RsNearbyFailure failure;

/// Create a copy of RsNearbyResult
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsNearbyResult_FailedCopyWith<RsNearbyResult_Failed> get copyWith => _$RsNearbyResult_FailedCopyWithImpl<RsNearbyResult_Failed>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsNearbyResult_Failed&&(identical(other.failure, failure) || other.failure == failure));
}


@override
int get hashCode => Object.hash(runtimeType,failure);

@override
String toString() {
  return 'RsNearbyResult.failed(failure: $failure)';
}


}

/// @nodoc
abstract mixin class $RsNearbyResult_FailedCopyWith<$Res> implements $RsNearbyResultCopyWith<$Res> {
  factory $RsNearbyResult_FailedCopyWith(RsNearbyResult_Failed value, $Res Function(RsNearbyResult_Failed) _then) = _$RsNearbyResult_FailedCopyWithImpl;
@useResult
$Res call({
 RsNearbyFailure failure
});




}
/// @nodoc
class _$RsNearbyResult_FailedCopyWithImpl<$Res>
    implements $RsNearbyResult_FailedCopyWith<$Res> {
  _$RsNearbyResult_FailedCopyWithImpl(this._self, this._then);

  final RsNearbyResult_Failed _self;
  final $Res Function(RsNearbyResult_Failed) _then;

/// Create a copy of RsNearbyResult
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? failure = null,}) {
  return _then(RsNearbyResult_Failed(
failure: null == failure ? _self.failure : failure // ignore: cast_nullable_to_non_nullable
as RsNearbyFailure,
  ));
}


}

// dart format on
