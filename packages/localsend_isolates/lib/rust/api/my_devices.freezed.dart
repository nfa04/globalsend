// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'my_devices.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$RsMyDevicesEvent {





@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsMyDevicesEvent);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
  return 'RsMyDevicesEvent()';
}


}

/// @nodoc
class $RsMyDevicesEventCopyWith<$Res>  {
$RsMyDevicesEventCopyWith(RsMyDevicesEvent _, $Res Function(RsMyDevicesEvent) __);
}


/// Adds pattern-matching-related methods to [RsMyDevicesEvent].
extension RsMyDevicesEventPatterns on RsMyDevicesEvent {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( RsMyDevicesEvent_ServerConnected value)?  serverConnected,TResult Function( RsMyDevicesEvent_ServerDisconnected value)?  serverDisconnected,TResult Function( RsMyDevicesEvent_Online value)?  online,TResult Function( RsMyDevicesEvent_Offline value)?  offline,TResult Function( RsMyDevicesEvent_Incoming value)?  incoming,TResult Function( RsMyDevicesEvent_FileIncoming value)?  fileIncoming,TResult Function( RsMyDevicesEvent_FileRequested value)?  fileRequested,TResult Function( RsMyDevicesEvent_Accepted value)?  accepted,TResult Function( RsMyDevicesEvent_Progress value)?  progress,TResult Function( RsMyDevicesEvent_FileDone value)?  fileDone,TResult Function( RsMyDevicesEvent_SessionEnded value)?  sessionEnded,required TResult orElse(),}){
final _that = this;
switch (_that) {
case RsMyDevicesEvent_ServerConnected() when serverConnected != null:
return serverConnected(_that);case RsMyDevicesEvent_ServerDisconnected() when serverDisconnected != null:
return serverDisconnected(_that);case RsMyDevicesEvent_Online() when online != null:
return online(_that);case RsMyDevicesEvent_Offline() when offline != null:
return offline(_that);case RsMyDevicesEvent_Incoming() when incoming != null:
return incoming(_that);case RsMyDevicesEvent_FileIncoming() when fileIncoming != null:
return fileIncoming(_that);case RsMyDevicesEvent_FileRequested() when fileRequested != null:
return fileRequested(_that);case RsMyDevicesEvent_Accepted() when accepted != null:
return accepted(_that);case RsMyDevicesEvent_Progress() when progress != null:
return progress(_that);case RsMyDevicesEvent_FileDone() when fileDone != null:
return fileDone(_that);case RsMyDevicesEvent_SessionEnded() when sessionEnded != null:
return sessionEnded(_that);case _:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( RsMyDevicesEvent_ServerConnected value)  serverConnected,required TResult Function( RsMyDevicesEvent_ServerDisconnected value)  serverDisconnected,required TResult Function( RsMyDevicesEvent_Online value)  online,required TResult Function( RsMyDevicesEvent_Offline value)  offline,required TResult Function( RsMyDevicesEvent_Incoming value)  incoming,required TResult Function( RsMyDevicesEvent_FileIncoming value)  fileIncoming,required TResult Function( RsMyDevicesEvent_FileRequested value)  fileRequested,required TResult Function( RsMyDevicesEvent_Accepted value)  accepted,required TResult Function( RsMyDevicesEvent_Progress value)  progress,required TResult Function( RsMyDevicesEvent_FileDone value)  fileDone,required TResult Function( RsMyDevicesEvent_SessionEnded value)  sessionEnded,}){
final _that = this;
switch (_that) {
case RsMyDevicesEvent_ServerConnected():
return serverConnected(_that);case RsMyDevicesEvent_ServerDisconnected():
return serverDisconnected(_that);case RsMyDevicesEvent_Online():
return online(_that);case RsMyDevicesEvent_Offline():
return offline(_that);case RsMyDevicesEvent_Incoming():
return incoming(_that);case RsMyDevicesEvent_FileIncoming():
return fileIncoming(_that);case RsMyDevicesEvent_FileRequested():
return fileRequested(_that);case RsMyDevicesEvent_Accepted():
return accepted(_that);case RsMyDevicesEvent_Progress():
return progress(_that);case RsMyDevicesEvent_FileDone():
return fileDone(_that);case RsMyDevicesEvent_SessionEnded():
return sessionEnded(_that);}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( RsMyDevicesEvent_ServerConnected value)?  serverConnected,TResult? Function( RsMyDevicesEvent_ServerDisconnected value)?  serverDisconnected,TResult? Function( RsMyDevicesEvent_Online value)?  online,TResult? Function( RsMyDevicesEvent_Offline value)?  offline,TResult? Function( RsMyDevicesEvent_Incoming value)?  incoming,TResult? Function( RsMyDevicesEvent_FileIncoming value)?  fileIncoming,TResult? Function( RsMyDevicesEvent_FileRequested value)?  fileRequested,TResult? Function( RsMyDevicesEvent_Accepted value)?  accepted,TResult? Function( RsMyDevicesEvent_Progress value)?  progress,TResult? Function( RsMyDevicesEvent_FileDone value)?  fileDone,TResult? Function( RsMyDevicesEvent_SessionEnded value)?  sessionEnded,}){
final _that = this;
switch (_that) {
case RsMyDevicesEvent_ServerConnected() when serverConnected != null:
return serverConnected(_that);case RsMyDevicesEvent_ServerDisconnected() when serverDisconnected != null:
return serverDisconnected(_that);case RsMyDevicesEvent_Online() when online != null:
return online(_that);case RsMyDevicesEvent_Offline() when offline != null:
return offline(_that);case RsMyDevicesEvent_Incoming() when incoming != null:
return incoming(_that);case RsMyDevicesEvent_FileIncoming() when fileIncoming != null:
return fileIncoming(_that);case RsMyDevicesEvent_FileRequested() when fileRequested != null:
return fileRequested(_that);case RsMyDevicesEvent_Accepted() when accepted != null:
return accepted(_that);case RsMyDevicesEvent_Progress() when progress != null:
return progress(_that);case RsMyDevicesEvent_FileDone() when fileDone != null:
return fileDone(_that);case RsMyDevicesEvent_SessionEnded() when sessionEnded != null:
return sessionEnded(_that);case _:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function()?  serverConnected,TResult Function( String error)?  serverDisconnected,TResult Function( String peerId)?  online,TResult Function( String peerId)?  offline,TResult Function( String sessionId,  String peerId,  List<FileDto> files)?  incoming,TResult Function( String sessionId,  String fileId)?  fileIncoming,TResult Function( String sessionId,  String fileId)?  fileRequested,TResult Function( String sessionId,  List<String> fileIds)?  accepted,TResult Function( String sessionId,  String fileId,  BigInt bytes)?  progress,TResult Function( String sessionId,  String fileId,  String? error)?  fileDone,TResult Function( String sessionId,  RsSessionResult result)?  sessionEnded,required TResult orElse(),}) {final _that = this;
switch (_that) {
case RsMyDevicesEvent_ServerConnected() when serverConnected != null:
return serverConnected();case RsMyDevicesEvent_ServerDisconnected() when serverDisconnected != null:
return serverDisconnected(_that.error);case RsMyDevicesEvent_Online() when online != null:
return online(_that.peerId);case RsMyDevicesEvent_Offline() when offline != null:
return offline(_that.peerId);case RsMyDevicesEvent_Incoming() when incoming != null:
return incoming(_that.sessionId,_that.peerId,_that.files);case RsMyDevicesEvent_FileIncoming() when fileIncoming != null:
return fileIncoming(_that.sessionId,_that.fileId);case RsMyDevicesEvent_FileRequested() when fileRequested != null:
return fileRequested(_that.sessionId,_that.fileId);case RsMyDevicesEvent_Accepted() when accepted != null:
return accepted(_that.sessionId,_that.fileIds);case RsMyDevicesEvent_Progress() when progress != null:
return progress(_that.sessionId,_that.fileId,_that.bytes);case RsMyDevicesEvent_FileDone() when fileDone != null:
return fileDone(_that.sessionId,_that.fileId,_that.error);case RsMyDevicesEvent_SessionEnded() when sessionEnded != null:
return sessionEnded(_that.sessionId,_that.result);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function()  serverConnected,required TResult Function( String error)  serverDisconnected,required TResult Function( String peerId)  online,required TResult Function( String peerId)  offline,required TResult Function( String sessionId,  String peerId,  List<FileDto> files)  incoming,required TResult Function( String sessionId,  String fileId)  fileIncoming,required TResult Function( String sessionId,  String fileId)  fileRequested,required TResult Function( String sessionId,  List<String> fileIds)  accepted,required TResult Function( String sessionId,  String fileId,  BigInt bytes)  progress,required TResult Function( String sessionId,  String fileId,  String? error)  fileDone,required TResult Function( String sessionId,  RsSessionResult result)  sessionEnded,}) {final _that = this;
switch (_that) {
case RsMyDevicesEvent_ServerConnected():
return serverConnected();case RsMyDevicesEvent_ServerDisconnected():
return serverDisconnected(_that.error);case RsMyDevicesEvent_Online():
return online(_that.peerId);case RsMyDevicesEvent_Offline():
return offline(_that.peerId);case RsMyDevicesEvent_Incoming():
return incoming(_that.sessionId,_that.peerId,_that.files);case RsMyDevicesEvent_FileIncoming():
return fileIncoming(_that.sessionId,_that.fileId);case RsMyDevicesEvent_FileRequested():
return fileRequested(_that.sessionId,_that.fileId);case RsMyDevicesEvent_Accepted():
return accepted(_that.sessionId,_that.fileIds);case RsMyDevicesEvent_Progress():
return progress(_that.sessionId,_that.fileId,_that.bytes);case RsMyDevicesEvent_FileDone():
return fileDone(_that.sessionId,_that.fileId,_that.error);case RsMyDevicesEvent_SessionEnded():
return sessionEnded(_that.sessionId,_that.result);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function()?  serverConnected,TResult? Function( String error)?  serverDisconnected,TResult? Function( String peerId)?  online,TResult? Function( String peerId)?  offline,TResult? Function( String sessionId,  String peerId,  List<FileDto> files)?  incoming,TResult? Function( String sessionId,  String fileId)?  fileIncoming,TResult? Function( String sessionId,  String fileId)?  fileRequested,TResult? Function( String sessionId,  List<String> fileIds)?  accepted,TResult? Function( String sessionId,  String fileId,  BigInt bytes)?  progress,TResult? Function( String sessionId,  String fileId,  String? error)?  fileDone,TResult? Function( String sessionId,  RsSessionResult result)?  sessionEnded,}) {final _that = this;
switch (_that) {
case RsMyDevicesEvent_ServerConnected() when serverConnected != null:
return serverConnected();case RsMyDevicesEvent_ServerDisconnected() when serverDisconnected != null:
return serverDisconnected(_that.error);case RsMyDevicesEvent_Online() when online != null:
return online(_that.peerId);case RsMyDevicesEvent_Offline() when offline != null:
return offline(_that.peerId);case RsMyDevicesEvent_Incoming() when incoming != null:
return incoming(_that.sessionId,_that.peerId,_that.files);case RsMyDevicesEvent_FileIncoming() when fileIncoming != null:
return fileIncoming(_that.sessionId,_that.fileId);case RsMyDevicesEvent_FileRequested() when fileRequested != null:
return fileRequested(_that.sessionId,_that.fileId);case RsMyDevicesEvent_Accepted() when accepted != null:
return accepted(_that.sessionId,_that.fileIds);case RsMyDevicesEvent_Progress() when progress != null:
return progress(_that.sessionId,_that.fileId,_that.bytes);case RsMyDevicesEvent_FileDone() when fileDone != null:
return fileDone(_that.sessionId,_that.fileId,_that.error);case RsMyDevicesEvent_SessionEnded() when sessionEnded != null:
return sessionEnded(_that.sessionId,_that.result);case _:
  return null;

}
}

}

/// @nodoc


class RsMyDevicesEvent_ServerConnected extends RsMyDevicesEvent {
  const RsMyDevicesEvent_ServerConnected(): super._();
  






@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsMyDevicesEvent_ServerConnected);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
  return 'RsMyDevicesEvent.serverConnected()';
}


}




/// @nodoc


class RsMyDevicesEvent_ServerDisconnected extends RsMyDevicesEvent {
  const RsMyDevicesEvent_ServerDisconnected({required this.error}): super._();
  

 final  String error;

/// Create a copy of RsMyDevicesEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsMyDevicesEvent_ServerDisconnectedCopyWith<RsMyDevicesEvent_ServerDisconnected> get copyWith => _$RsMyDevicesEvent_ServerDisconnectedCopyWithImpl<RsMyDevicesEvent_ServerDisconnected>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsMyDevicesEvent_ServerDisconnected&&(identical(other.error, error) || other.error == error));
}


@override
int get hashCode => Object.hash(runtimeType,error);

@override
String toString() {
  return 'RsMyDevicesEvent.serverDisconnected(error: $error)';
}


}

/// @nodoc
abstract mixin class $RsMyDevicesEvent_ServerDisconnectedCopyWith<$Res> implements $RsMyDevicesEventCopyWith<$Res> {
  factory $RsMyDevicesEvent_ServerDisconnectedCopyWith(RsMyDevicesEvent_ServerDisconnected value, $Res Function(RsMyDevicesEvent_ServerDisconnected) _then) = _$RsMyDevicesEvent_ServerDisconnectedCopyWithImpl;
@useResult
$Res call({
 String error
});




}
/// @nodoc
class _$RsMyDevicesEvent_ServerDisconnectedCopyWithImpl<$Res>
    implements $RsMyDevicesEvent_ServerDisconnectedCopyWith<$Res> {
  _$RsMyDevicesEvent_ServerDisconnectedCopyWithImpl(this._self, this._then);

  final RsMyDevicesEvent_ServerDisconnected _self;
  final $Res Function(RsMyDevicesEvent_ServerDisconnected) _then;

/// Create a copy of RsMyDevicesEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? error = null,}) {
  return _then(RsMyDevicesEvent_ServerDisconnected(
error: null == error ? _self.error : error // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class RsMyDevicesEvent_Online extends RsMyDevicesEvent {
  const RsMyDevicesEvent_Online({required this.peerId}): super._();
  

 final  String peerId;

/// Create a copy of RsMyDevicesEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsMyDevicesEvent_OnlineCopyWith<RsMyDevicesEvent_Online> get copyWith => _$RsMyDevicesEvent_OnlineCopyWithImpl<RsMyDevicesEvent_Online>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsMyDevicesEvent_Online&&(identical(other.peerId, peerId) || other.peerId == peerId));
}


@override
int get hashCode => Object.hash(runtimeType,peerId);

@override
String toString() {
  return 'RsMyDevicesEvent.online(peerId: $peerId)';
}


}

/// @nodoc
abstract mixin class $RsMyDevicesEvent_OnlineCopyWith<$Res> implements $RsMyDevicesEventCopyWith<$Res> {
  factory $RsMyDevicesEvent_OnlineCopyWith(RsMyDevicesEvent_Online value, $Res Function(RsMyDevicesEvent_Online) _then) = _$RsMyDevicesEvent_OnlineCopyWithImpl;
@useResult
$Res call({
 String peerId
});




}
/// @nodoc
class _$RsMyDevicesEvent_OnlineCopyWithImpl<$Res>
    implements $RsMyDevicesEvent_OnlineCopyWith<$Res> {
  _$RsMyDevicesEvent_OnlineCopyWithImpl(this._self, this._then);

  final RsMyDevicesEvent_Online _self;
  final $Res Function(RsMyDevicesEvent_Online) _then;

/// Create a copy of RsMyDevicesEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? peerId = null,}) {
  return _then(RsMyDevicesEvent_Online(
peerId: null == peerId ? _self.peerId : peerId // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class RsMyDevicesEvent_Offline extends RsMyDevicesEvent {
  const RsMyDevicesEvent_Offline({required this.peerId}): super._();
  

 final  String peerId;

/// Create a copy of RsMyDevicesEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsMyDevicesEvent_OfflineCopyWith<RsMyDevicesEvent_Offline> get copyWith => _$RsMyDevicesEvent_OfflineCopyWithImpl<RsMyDevicesEvent_Offline>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsMyDevicesEvent_Offline&&(identical(other.peerId, peerId) || other.peerId == peerId));
}


@override
int get hashCode => Object.hash(runtimeType,peerId);

@override
String toString() {
  return 'RsMyDevicesEvent.offline(peerId: $peerId)';
}


}

/// @nodoc
abstract mixin class $RsMyDevicesEvent_OfflineCopyWith<$Res> implements $RsMyDevicesEventCopyWith<$Res> {
  factory $RsMyDevicesEvent_OfflineCopyWith(RsMyDevicesEvent_Offline value, $Res Function(RsMyDevicesEvent_Offline) _then) = _$RsMyDevicesEvent_OfflineCopyWithImpl;
@useResult
$Res call({
 String peerId
});




}
/// @nodoc
class _$RsMyDevicesEvent_OfflineCopyWithImpl<$Res>
    implements $RsMyDevicesEvent_OfflineCopyWith<$Res> {
  _$RsMyDevicesEvent_OfflineCopyWithImpl(this._self, this._then);

  final RsMyDevicesEvent_Offline _self;
  final $Res Function(RsMyDevicesEvent_Offline) _then;

/// Create a copy of RsMyDevicesEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? peerId = null,}) {
  return _then(RsMyDevicesEvent_Offline(
peerId: null == peerId ? _self.peerId : peerId // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class RsMyDevicesEvent_Incoming extends RsMyDevicesEvent {
  const RsMyDevicesEvent_Incoming({required this.sessionId, required this.peerId, required final  List<FileDto> files}): _files = files,super._();
  

 final  String sessionId;
 final  String peerId;
 final  List<FileDto> _files;
 List<FileDto> get files {
  if (_files is EqualUnmodifiableListView) return _files;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_files);
}


/// Create a copy of RsMyDevicesEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsMyDevicesEvent_IncomingCopyWith<RsMyDevicesEvent_Incoming> get copyWith => _$RsMyDevicesEvent_IncomingCopyWithImpl<RsMyDevicesEvent_Incoming>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsMyDevicesEvent_Incoming&&(identical(other.sessionId, sessionId) || other.sessionId == sessionId)&&(identical(other.peerId, peerId) || other.peerId == peerId)&&const DeepCollectionEquality().equals(other._files, _files));
}


@override
int get hashCode => Object.hash(runtimeType,sessionId,peerId,const DeepCollectionEquality().hash(_files));

@override
String toString() {
  return 'RsMyDevicesEvent.incoming(sessionId: $sessionId, peerId: $peerId, files: $files)';
}


}

/// @nodoc
abstract mixin class $RsMyDevicesEvent_IncomingCopyWith<$Res> implements $RsMyDevicesEventCopyWith<$Res> {
  factory $RsMyDevicesEvent_IncomingCopyWith(RsMyDevicesEvent_Incoming value, $Res Function(RsMyDevicesEvent_Incoming) _then) = _$RsMyDevicesEvent_IncomingCopyWithImpl;
@useResult
$Res call({
 String sessionId, String peerId, List<FileDto> files
});




}
/// @nodoc
class _$RsMyDevicesEvent_IncomingCopyWithImpl<$Res>
    implements $RsMyDevicesEvent_IncomingCopyWith<$Res> {
  _$RsMyDevicesEvent_IncomingCopyWithImpl(this._self, this._then);

  final RsMyDevicesEvent_Incoming _self;
  final $Res Function(RsMyDevicesEvent_Incoming) _then;

/// Create a copy of RsMyDevicesEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? sessionId = null,Object? peerId = null,Object? files = null,}) {
  return _then(RsMyDevicesEvent_Incoming(
sessionId: null == sessionId ? _self.sessionId : sessionId // ignore: cast_nullable_to_non_nullable
as String,peerId: null == peerId ? _self.peerId : peerId // ignore: cast_nullable_to_non_nullable
as String,files: null == files ? _self._files : files // ignore: cast_nullable_to_non_nullable
as List<FileDto>,
  ));
}


}

/// @nodoc


class RsMyDevicesEvent_FileIncoming extends RsMyDevicesEvent {
  const RsMyDevicesEvent_FileIncoming({required this.sessionId, required this.fileId}): super._();
  

 final  String sessionId;
 final  String fileId;

/// Create a copy of RsMyDevicesEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsMyDevicesEvent_FileIncomingCopyWith<RsMyDevicesEvent_FileIncoming> get copyWith => _$RsMyDevicesEvent_FileIncomingCopyWithImpl<RsMyDevicesEvent_FileIncoming>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsMyDevicesEvent_FileIncoming&&(identical(other.sessionId, sessionId) || other.sessionId == sessionId)&&(identical(other.fileId, fileId) || other.fileId == fileId));
}


@override
int get hashCode => Object.hash(runtimeType,sessionId,fileId);

@override
String toString() {
  return 'RsMyDevicesEvent.fileIncoming(sessionId: $sessionId, fileId: $fileId)';
}


}

/// @nodoc
abstract mixin class $RsMyDevicesEvent_FileIncomingCopyWith<$Res> implements $RsMyDevicesEventCopyWith<$Res> {
  factory $RsMyDevicesEvent_FileIncomingCopyWith(RsMyDevicesEvent_FileIncoming value, $Res Function(RsMyDevicesEvent_FileIncoming) _then) = _$RsMyDevicesEvent_FileIncomingCopyWithImpl;
@useResult
$Res call({
 String sessionId, String fileId
});




}
/// @nodoc
class _$RsMyDevicesEvent_FileIncomingCopyWithImpl<$Res>
    implements $RsMyDevicesEvent_FileIncomingCopyWith<$Res> {
  _$RsMyDevicesEvent_FileIncomingCopyWithImpl(this._self, this._then);

  final RsMyDevicesEvent_FileIncoming _self;
  final $Res Function(RsMyDevicesEvent_FileIncoming) _then;

/// Create a copy of RsMyDevicesEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? sessionId = null,Object? fileId = null,}) {
  return _then(RsMyDevicesEvent_FileIncoming(
sessionId: null == sessionId ? _self.sessionId : sessionId // ignore: cast_nullable_to_non_nullable
as String,fileId: null == fileId ? _self.fileId : fileId // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class RsMyDevicesEvent_FileRequested extends RsMyDevicesEvent {
  const RsMyDevicesEvent_FileRequested({required this.sessionId, required this.fileId}): super._();
  

 final  String sessionId;
 final  String fileId;

/// Create a copy of RsMyDevicesEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsMyDevicesEvent_FileRequestedCopyWith<RsMyDevicesEvent_FileRequested> get copyWith => _$RsMyDevicesEvent_FileRequestedCopyWithImpl<RsMyDevicesEvent_FileRequested>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsMyDevicesEvent_FileRequested&&(identical(other.sessionId, sessionId) || other.sessionId == sessionId)&&(identical(other.fileId, fileId) || other.fileId == fileId));
}


@override
int get hashCode => Object.hash(runtimeType,sessionId,fileId);

@override
String toString() {
  return 'RsMyDevicesEvent.fileRequested(sessionId: $sessionId, fileId: $fileId)';
}


}

/// @nodoc
abstract mixin class $RsMyDevicesEvent_FileRequestedCopyWith<$Res> implements $RsMyDevicesEventCopyWith<$Res> {
  factory $RsMyDevicesEvent_FileRequestedCopyWith(RsMyDevicesEvent_FileRequested value, $Res Function(RsMyDevicesEvent_FileRequested) _then) = _$RsMyDevicesEvent_FileRequestedCopyWithImpl;
@useResult
$Res call({
 String sessionId, String fileId
});




}
/// @nodoc
class _$RsMyDevicesEvent_FileRequestedCopyWithImpl<$Res>
    implements $RsMyDevicesEvent_FileRequestedCopyWith<$Res> {
  _$RsMyDevicesEvent_FileRequestedCopyWithImpl(this._self, this._then);

  final RsMyDevicesEvent_FileRequested _self;
  final $Res Function(RsMyDevicesEvent_FileRequested) _then;

/// Create a copy of RsMyDevicesEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? sessionId = null,Object? fileId = null,}) {
  return _then(RsMyDevicesEvent_FileRequested(
sessionId: null == sessionId ? _self.sessionId : sessionId // ignore: cast_nullable_to_non_nullable
as String,fileId: null == fileId ? _self.fileId : fileId // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class RsMyDevicesEvent_Accepted extends RsMyDevicesEvent {
  const RsMyDevicesEvent_Accepted({required this.sessionId, required final  List<String> fileIds}): _fileIds = fileIds,super._();
  

 final  String sessionId;
 final  List<String> _fileIds;
 List<String> get fileIds {
  if (_fileIds is EqualUnmodifiableListView) return _fileIds;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_fileIds);
}


/// Create a copy of RsMyDevicesEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsMyDevicesEvent_AcceptedCopyWith<RsMyDevicesEvent_Accepted> get copyWith => _$RsMyDevicesEvent_AcceptedCopyWithImpl<RsMyDevicesEvent_Accepted>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsMyDevicesEvent_Accepted&&(identical(other.sessionId, sessionId) || other.sessionId == sessionId)&&const DeepCollectionEquality().equals(other._fileIds, _fileIds));
}


@override
int get hashCode => Object.hash(runtimeType,sessionId,const DeepCollectionEquality().hash(_fileIds));

@override
String toString() {
  return 'RsMyDevicesEvent.accepted(sessionId: $sessionId, fileIds: $fileIds)';
}


}

/// @nodoc
abstract mixin class $RsMyDevicesEvent_AcceptedCopyWith<$Res> implements $RsMyDevicesEventCopyWith<$Res> {
  factory $RsMyDevicesEvent_AcceptedCopyWith(RsMyDevicesEvent_Accepted value, $Res Function(RsMyDevicesEvent_Accepted) _then) = _$RsMyDevicesEvent_AcceptedCopyWithImpl;
@useResult
$Res call({
 String sessionId, List<String> fileIds
});




}
/// @nodoc
class _$RsMyDevicesEvent_AcceptedCopyWithImpl<$Res>
    implements $RsMyDevicesEvent_AcceptedCopyWith<$Res> {
  _$RsMyDevicesEvent_AcceptedCopyWithImpl(this._self, this._then);

  final RsMyDevicesEvent_Accepted _self;
  final $Res Function(RsMyDevicesEvent_Accepted) _then;

/// Create a copy of RsMyDevicesEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? sessionId = null,Object? fileIds = null,}) {
  return _then(RsMyDevicesEvent_Accepted(
sessionId: null == sessionId ? _self.sessionId : sessionId // ignore: cast_nullable_to_non_nullable
as String,fileIds: null == fileIds ? _self._fileIds : fileIds // ignore: cast_nullable_to_non_nullable
as List<String>,
  ));
}


}

/// @nodoc


class RsMyDevicesEvent_Progress extends RsMyDevicesEvent {
  const RsMyDevicesEvent_Progress({required this.sessionId, required this.fileId, required this.bytes}): super._();
  

 final  String sessionId;
 final  String fileId;
 final  BigInt bytes;

/// Create a copy of RsMyDevicesEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsMyDevicesEvent_ProgressCopyWith<RsMyDevicesEvent_Progress> get copyWith => _$RsMyDevicesEvent_ProgressCopyWithImpl<RsMyDevicesEvent_Progress>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsMyDevicesEvent_Progress&&(identical(other.sessionId, sessionId) || other.sessionId == sessionId)&&(identical(other.fileId, fileId) || other.fileId == fileId)&&(identical(other.bytes, bytes) || other.bytes == bytes));
}


@override
int get hashCode => Object.hash(runtimeType,sessionId,fileId,bytes);

@override
String toString() {
  return 'RsMyDevicesEvent.progress(sessionId: $sessionId, fileId: $fileId, bytes: $bytes)';
}


}

/// @nodoc
abstract mixin class $RsMyDevicesEvent_ProgressCopyWith<$Res> implements $RsMyDevicesEventCopyWith<$Res> {
  factory $RsMyDevicesEvent_ProgressCopyWith(RsMyDevicesEvent_Progress value, $Res Function(RsMyDevicesEvent_Progress) _then) = _$RsMyDevicesEvent_ProgressCopyWithImpl;
@useResult
$Res call({
 String sessionId, String fileId, BigInt bytes
});




}
/// @nodoc
class _$RsMyDevicesEvent_ProgressCopyWithImpl<$Res>
    implements $RsMyDevicesEvent_ProgressCopyWith<$Res> {
  _$RsMyDevicesEvent_ProgressCopyWithImpl(this._self, this._then);

  final RsMyDevicesEvent_Progress _self;
  final $Res Function(RsMyDevicesEvent_Progress) _then;

/// Create a copy of RsMyDevicesEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? sessionId = null,Object? fileId = null,Object? bytes = null,}) {
  return _then(RsMyDevicesEvent_Progress(
sessionId: null == sessionId ? _self.sessionId : sessionId // ignore: cast_nullable_to_non_nullable
as String,fileId: null == fileId ? _self.fileId : fileId // ignore: cast_nullable_to_non_nullable
as String,bytes: null == bytes ? _self.bytes : bytes // ignore: cast_nullable_to_non_nullable
as BigInt,
  ));
}


}

/// @nodoc


class RsMyDevicesEvent_FileDone extends RsMyDevicesEvent {
  const RsMyDevicesEvent_FileDone({required this.sessionId, required this.fileId, this.error}): super._();
  

 final  String sessionId;
 final  String fileId;
 final  String? error;

/// Create a copy of RsMyDevicesEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsMyDevicesEvent_FileDoneCopyWith<RsMyDevicesEvent_FileDone> get copyWith => _$RsMyDevicesEvent_FileDoneCopyWithImpl<RsMyDevicesEvent_FileDone>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsMyDevicesEvent_FileDone&&(identical(other.sessionId, sessionId) || other.sessionId == sessionId)&&(identical(other.fileId, fileId) || other.fileId == fileId)&&(identical(other.error, error) || other.error == error));
}


@override
int get hashCode => Object.hash(runtimeType,sessionId,fileId,error);

@override
String toString() {
  return 'RsMyDevicesEvent.fileDone(sessionId: $sessionId, fileId: $fileId, error: $error)';
}


}

/// @nodoc
abstract mixin class $RsMyDevicesEvent_FileDoneCopyWith<$Res> implements $RsMyDevicesEventCopyWith<$Res> {
  factory $RsMyDevicesEvent_FileDoneCopyWith(RsMyDevicesEvent_FileDone value, $Res Function(RsMyDevicesEvent_FileDone) _then) = _$RsMyDevicesEvent_FileDoneCopyWithImpl;
@useResult
$Res call({
 String sessionId, String fileId, String? error
});




}
/// @nodoc
class _$RsMyDevicesEvent_FileDoneCopyWithImpl<$Res>
    implements $RsMyDevicesEvent_FileDoneCopyWith<$Res> {
  _$RsMyDevicesEvent_FileDoneCopyWithImpl(this._self, this._then);

  final RsMyDevicesEvent_FileDone _self;
  final $Res Function(RsMyDevicesEvent_FileDone) _then;

/// Create a copy of RsMyDevicesEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? sessionId = null,Object? fileId = null,Object? error = freezed,}) {
  return _then(RsMyDevicesEvent_FileDone(
sessionId: null == sessionId ? _self.sessionId : sessionId // ignore: cast_nullable_to_non_nullable
as String,fileId: null == fileId ? _self.fileId : fileId // ignore: cast_nullable_to_non_nullable
as String,error: freezed == error ? _self.error : error // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}


}

/// @nodoc


class RsMyDevicesEvent_SessionEnded extends RsMyDevicesEvent {
  const RsMyDevicesEvent_SessionEnded({required this.sessionId, required this.result}): super._();
  

 final  String sessionId;
 final  RsSessionResult result;

/// Create a copy of RsMyDevicesEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsMyDevicesEvent_SessionEndedCopyWith<RsMyDevicesEvent_SessionEnded> get copyWith => _$RsMyDevicesEvent_SessionEndedCopyWithImpl<RsMyDevicesEvent_SessionEnded>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsMyDevicesEvent_SessionEnded&&(identical(other.sessionId, sessionId) || other.sessionId == sessionId)&&(identical(other.result, result) || other.result == result));
}


@override
int get hashCode => Object.hash(runtimeType,sessionId,result);

@override
String toString() {
  return 'RsMyDevicesEvent.sessionEnded(sessionId: $sessionId, result: $result)';
}


}

/// @nodoc
abstract mixin class $RsMyDevicesEvent_SessionEndedCopyWith<$Res> implements $RsMyDevicesEventCopyWith<$Res> {
  factory $RsMyDevicesEvent_SessionEndedCopyWith(RsMyDevicesEvent_SessionEnded value, $Res Function(RsMyDevicesEvent_SessionEnded) _then) = _$RsMyDevicesEvent_SessionEndedCopyWithImpl;
@useResult
$Res call({
 String sessionId, RsSessionResult result
});


$RsSessionResultCopyWith<$Res> get result;

}
/// @nodoc
class _$RsMyDevicesEvent_SessionEndedCopyWithImpl<$Res>
    implements $RsMyDevicesEvent_SessionEndedCopyWith<$Res> {
  _$RsMyDevicesEvent_SessionEndedCopyWithImpl(this._self, this._then);

  final RsMyDevicesEvent_SessionEnded _self;
  final $Res Function(RsMyDevicesEvent_SessionEnded) _then;

/// Create a copy of RsMyDevicesEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? sessionId = null,Object? result = null,}) {
  return _then(RsMyDevicesEvent_SessionEnded(
sessionId: null == sessionId ? _self.sessionId : sessionId // ignore: cast_nullable_to_non_nullable
as String,result: null == result ? _self.result : result // ignore: cast_nullable_to_non_nullable
as RsSessionResult,
  ));
}

/// Create a copy of RsMyDevicesEvent
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$RsSessionResultCopyWith<$Res> get result {
  
  return $RsSessionResultCopyWith<$Res>(_self.result, (value) {
    return _then(_self.copyWith(result: value));
  });
}
}

/// @nodoc
mixin _$RsSessionResult {





@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsSessionResult);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
  return 'RsSessionResult()';
}


}

/// @nodoc
class $RsSessionResultCopyWith<$Res>  {
$RsSessionResultCopyWith(RsSessionResult _, $Res Function(RsSessionResult) __);
}


/// Adds pattern-matching-related methods to [RsSessionResult].
extension RsSessionResultPatterns on RsSessionResult {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( RsSessionResult_Finished value)?  finished,TResult Function( RsSessionResult_Declined value)?  declined,TResult Function( RsSessionResult_Cancelled value)?  cancelled,TResult Function( RsSessionResult_Failed value)?  failed,required TResult orElse(),}){
final _that = this;
switch (_that) {
case RsSessionResult_Finished() when finished != null:
return finished(_that);case RsSessionResult_Declined() when declined != null:
return declined(_that);case RsSessionResult_Cancelled() when cancelled != null:
return cancelled(_that);case RsSessionResult_Failed() when failed != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( RsSessionResult_Finished value)  finished,required TResult Function( RsSessionResult_Declined value)  declined,required TResult Function( RsSessionResult_Cancelled value)  cancelled,required TResult Function( RsSessionResult_Failed value)  failed,}){
final _that = this;
switch (_that) {
case RsSessionResult_Finished():
return finished(_that);case RsSessionResult_Declined():
return declined(_that);case RsSessionResult_Cancelled():
return cancelled(_that);case RsSessionResult_Failed():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( RsSessionResult_Finished value)?  finished,TResult? Function( RsSessionResult_Declined value)?  declined,TResult? Function( RsSessionResult_Cancelled value)?  cancelled,TResult? Function( RsSessionResult_Failed value)?  failed,}){
final _that = this;
switch (_that) {
case RsSessionResult_Finished() when finished != null:
return finished(_that);case RsSessionResult_Declined() when declined != null:
return declined(_that);case RsSessionResult_Cancelled() when cancelled != null:
return cancelled(_that);case RsSessionResult_Failed() when failed != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function()?  finished,TResult Function()?  declined,TResult Function()?  cancelled,TResult Function( String error)?  failed,required TResult orElse(),}) {final _that = this;
switch (_that) {
case RsSessionResult_Finished() when finished != null:
return finished();case RsSessionResult_Declined() when declined != null:
return declined();case RsSessionResult_Cancelled() when cancelled != null:
return cancelled();case RsSessionResult_Failed() when failed != null:
return failed(_that.error);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function()  finished,required TResult Function()  declined,required TResult Function()  cancelled,required TResult Function( String error)  failed,}) {final _that = this;
switch (_that) {
case RsSessionResult_Finished():
return finished();case RsSessionResult_Declined():
return declined();case RsSessionResult_Cancelled():
return cancelled();case RsSessionResult_Failed():
return failed(_that.error);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function()?  finished,TResult? Function()?  declined,TResult? Function()?  cancelled,TResult? Function( String error)?  failed,}) {final _that = this;
switch (_that) {
case RsSessionResult_Finished() when finished != null:
return finished();case RsSessionResult_Declined() when declined != null:
return declined();case RsSessionResult_Cancelled() when cancelled != null:
return cancelled();case RsSessionResult_Failed() when failed != null:
return failed(_that.error);case _:
  return null;

}
}

}

/// @nodoc


class RsSessionResult_Finished extends RsSessionResult {
  const RsSessionResult_Finished(): super._();
  






@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsSessionResult_Finished);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
  return 'RsSessionResult.finished()';
}


}




/// @nodoc


class RsSessionResult_Declined extends RsSessionResult {
  const RsSessionResult_Declined(): super._();
  






@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsSessionResult_Declined);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
  return 'RsSessionResult.declined()';
}


}




/// @nodoc


class RsSessionResult_Cancelled extends RsSessionResult {
  const RsSessionResult_Cancelled(): super._();
  






@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsSessionResult_Cancelled);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
  return 'RsSessionResult.cancelled()';
}


}




/// @nodoc


class RsSessionResult_Failed extends RsSessionResult {
  const RsSessionResult_Failed({required this.error}): super._();
  

 final  String error;

/// Create a copy of RsSessionResult
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RsSessionResult_FailedCopyWith<RsSessionResult_Failed> get copyWith => _$RsSessionResult_FailedCopyWithImpl<RsSessionResult_Failed>(this, _$identity);



@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is RsSessionResult_Failed&&(identical(other.error, error) || other.error == error));
}


@override
int get hashCode => Object.hash(runtimeType,error);

@override
String toString() {
  return 'RsSessionResult.failed(error: $error)';
}


}

/// @nodoc
abstract mixin class $RsSessionResult_FailedCopyWith<$Res> implements $RsSessionResultCopyWith<$Res> {
  factory $RsSessionResult_FailedCopyWith(RsSessionResult_Failed value, $Res Function(RsSessionResult_Failed) _then) = _$RsSessionResult_FailedCopyWithImpl;
@useResult
$Res call({
 String error
});




}
/// @nodoc
class _$RsSessionResult_FailedCopyWithImpl<$Res>
    implements $RsSessionResult_FailedCopyWith<$Res> {
  _$RsSessionResult_FailedCopyWithImpl(this._self, this._then);

  final RsSessionResult_Failed _self;
  final $Res Function(RsSessionResult_Failed) _then;

/// Create a copy of RsSessionResult
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? error = null,}) {
  return _then(RsSessionResult_Failed(
error: null == error ? _self.error : error // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

// dart format on
