use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

pub use crate::academic::{
    AdmissionDecisionRequest, AdmissionDocumentRequest, AdmissionDocumentResponse,
    AdmissionPeriodResponse, AdmissionQuotaResponse, AdmissionResponse,
    CreateAdmissionPeriodRequest, CreateTeacherApplicationRequest, CreateTeacherVacancyRequest,
    CreateTransferRequest, EnrollStudent, EnrollmentResponse, RegisterAdmission,
    StudentDetailResponse, TeacherApplicationDecisionRequest, TeacherApplicationResponse,
    TeacherVacancyResponse, TermReportResponse, TransferGradeConversionRequest, TransferResponse,
    UpsertAdmissionQuotaRequest,
};
pub use crate::academic_ops::{
    AcademicTermItem, AcademicYearItem, AcademicYearRolloverRequest, AcademicYearRolloverResponse,
    AdmissionPeriodItem, AdmissionQuotaItem, AdmissionSummaryItem, AutoAssignClassesRequest,
    AutoAssignClassesResponse, CalculateCountResponse, CalculateSubjectSummariesRequest,
    CalculateTermReportsRequest, ClassRoomAvailabilityItem, ClassRoomItem,
    CreateAcademicTermRequest, CreateAcademicYearRequest, CreateClassRoomRequest,
    CreateGradeComponentRequest, CreateGradeLevelRequest, CreateSubjectRequest,
    CreateTeacherRequest, CreateTeachingAssignmentRequest, GradeComponentItem, GradeLevelItem,
    StudentGradeItem, SubjectItem, TeacherApplicationItem, TeacherItem, TeacherVacancyItem,
    TeachingAssignmentItem, TransferDecisionRequest, TransferItem, UpdateReportAttendanceRequest,
    UpsertStudentGradeRequest, VerifyDocumentRequest, VerifyDocumentResponse,
};

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateAdmissionRequest {
    pub applicant_user_id: i64,
    pub admission: RegisterAdmission,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PublishReportRequest {
    pub published: bool,
    pub decided_by_teacher_id: i64,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct YearQuery {
    pub academic_year_id: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct YearStatusQuery {
    pub academic_year_id: Option<i64>,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct VacancyStatusQuery {
    pub vacancy_id: Option<i64>,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct AvailabilityQuery {
    pub academic_year_id: i64,
    pub grade_level_id: Option<i16>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct GradeComponentQuery {
    pub academic_term_id: Option<i64>,
    pub teaching_assignment_id: Option<i64>,
}
